use std::{
    collections::HashSet,
    path::{Path, PathBuf},
};

use colored::Colorize;
use dialoguer::Confirm;

use crate::{
    end, end_error, error, header,
    log::Format,
    operations::model::{Action, Marker, OperationResult, PackageSelection, VersionDisplay},
    registry::{
        self,
        model::{Entry, Registry, Release},
    },
    start,
    state::State,
    step,
    table::{self, Table, cell::Cell, row::Row},
};

const SUGGESTION_THRESHOLD: f64 = 0.7;
const MAX_SUGGESTIONS: usize = 3;

#[derive(Copy, Clone, Debug)]
pub struct Output<'a> {
    pub output: &'a [PathBuf],
    pub mode: OutputMode,
}

impl<'a> Output<'a> {
    pub fn new(output: &'a [PathBuf], mode: OutputMode) -> Self {
        Self { output, mode }
    }
}

#[derive(Copy, Clone, Debug)]
pub enum OutputMode {
    Directory,
    File,
}

impl OutputMode {
    pub fn join_if_dir(&self, a: &Path, b: impl AsRef<Path>) -> PathBuf {
        match self {
            OutputMode::Directory => a.join(b),
            OutputMode::File => a.into(),
        }
    }
}

pub enum AcceptSync {
    No,
    YesWithPackages,
    YesNoPackages,
}

#[derive(Copy, Clone)]
pub enum ReleaseVersion<'a> {
    Latest,
    Other(&'a str),
}

impl<'a> ReleaseVersion<'a> {
    pub fn new(version: &'a str) -> Self {
        if version.to_lowercase() == "latest" {
            Self::Latest
        } else {
            Self::Other(version)
        }
    }

    pub fn is_latest(&self) -> bool {
        matches!(self, Self::Latest)
    }
}

// the downloaded release with its Release struct and downloaded JSON raw data.
// also, a bool telling this is the latest or not.
pub struct DownloadedRelease {
    pub release: Release,
    pub bytes: Vec<u8>,
    pub is_latest: bool,
}

fn suggest_similar<'a>(name: &str, pool: impl Iterator<Item = &'a str>) -> Vec<&'a str> {
    let mut scored: Vec<(f64, &str)> = pool
        .map(|candidate| (strsim::jaro_winkler(name, candidate), candidate))
        .filter(|(score, _)| *score >= SUGGESTION_THRESHOLD)
        .collect();

    scored.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap());
    scored
        .into_iter()
        .take(MAX_SUGGESTIONS)
        .map(|(_, n)| n)
        .collect()
}

pub fn confirm_action(action: &str, yes: bool) -> bool {
    yes || {
        eprintln!();
        Confirm::new()
            .with_prompt(format!(" {} {}", "-".green(), action))
            .default(true)
            .interact()
            .unwrap_or(false)
    }
}

pub fn filter_registry(registry: Registry, pkgs: &[String]) -> (Vec<Entry>, Vec<&str>) {
    let wanted: HashSet<&str> = pkgs.iter().map(String::as_str).collect();

    let found: Vec<Entry> = registry
        .0
        .into_iter()
        .filter(|e| wanted.contains(e.name.as_str()))
        .collect();

    let found_names: HashSet<&str> = found.iter().map(|e| e.name.as_str()).collect();

    let missing: Vec<&str> = pkgs
        .iter()
        .map(String::as_str)
        .filter(|name| !found_names.contains(name))
        .collect();

    (found, missing)
}

pub fn filter_registry_print(
    registry: Registry,
    pkgs: &[String],
    suggest_pool: &[String],
) -> Result<Vec<Entry>, ()> {
    let (entries, missing) = filter_registry(registry, pkgs);

    if missing.is_empty() {
        return Ok(entries);
    }

    for m in missing {
        let suggestions = suggest_similar(
            m,
            suggest_pool.iter().map(String::as_str).filter(|p| *p != m),
        );

        if suggestions.is_empty() {
            end_error!(
                "Package {} doesn't exist in the current registry.",
                m.quote()
            );
        } else {
            let list = suggestions
                .iter()
                .map(|s| s.quote().to_string())
                .collect::<Vec<_>>()
                .join(", ");

            end_error!(
                "Package {} doesn't exist in the current registry. Did you mean: {list}?",
                m.quote()
            );
        }
    }

    Err(())
}

pub const fn plural<'a>(count: usize, singular: &'a str, plural: &'a str) -> &'a str {
    if count == 1 { singular } else { plural }
}

pub fn write_entries(
    entries: &[Entry],
    orphaned: &[String],
    state: &State,
    display: VersionDisplay,
    verbose: bool,
    show_marker: bool,
) {
    let installed_version = |e: &Entry| state.get_package(&e.name).map(|pkg| pkg.version.clone());

    if verbose {
        for entry in entries {
            entry.print_detailed(installed_version(entry), show_marker);
        }
    } else {
        list_entries(entries, orphaned, state, display, |e| {
            (show_marker && state.package_exists(&e.name)).then_some(Marker::Installed)
        });
    }
}

pub fn list_entries(
    entries: &[Entry],
    orphaned: &[String],
    state: &State,
    display: VersionDisplay,
    marker: impl Fn(&Entry) -> Option<Marker>,
) {
    let installed_version = |e: &Entry| state.get_package(&e.name).map(|p| p.version.clone());

    let show_divergence = matches!(display, VersionDisplay::RegistryIfMatches)
        && entries
            .iter()
            .any(|e| installed_version(e).is_some_and(|v| v != e.source.purl.version));

    let mut table = Table::new().column("Name", table::LONG_COL);
    table = if show_divergence {
        table
            .column("Current", table::LONG_COL)
            .column("Registry", table::LONG_COL)
    } else {
        table.column("Version", table::LONG_COL)
    };

    let mut table = table.column("Source", table::SHORT_COL);

    // Shared by registry entries and orphans. None = no value
    let build_row = |name: Cell,
                     current: Option<String>,
                     registry: Option<String>,
                     source: Option<String>,
                     marker: Option<Marker>| {
        let mut cells = vec![name];

        if show_divergence {
            cells.push(current.map(|v| v.cyan()).into());
            cells.push(registry.map(|v| v.green()).into());
        } else {
            let version = match display {
                VersionDisplay::Installed => current,
                VersionDisplay::RegistryIfMatches => registry,
            };

            cells.push(version.map(|v| v.cyan()).into());
        }

        cells.push(source.map(|s| s.dimmed()).into());
        Row::new(cells).marker(marker)
    };

    for e in entries {
        let name = if e.deprecation.is_some() {
            e.name.strikethrough().dimmed()
        } else {
            e.name.normal()
        };

        table.push_row(build_row(
            name.into(),
            installed_version(e),
            Some(e.source.purl.version.clone()),
            Some(e.source.purl.kind.to_string()),
            marker(e),
        ));
    }

    for name in orphaned {
        // Orphans only have installed info, and only in Installed mode.
        let installed = match display {
            VersionDisplay::Installed => state.get_package(name),
            VersionDisplay::RegistryIfMatches => None,
        };

        table.push_row(build_row(
            name.as_str().into(),
            installed.map(|p| p.version.clone()),
            None,
            installed.map(|p| p.install_kind.to_string()),
            Some(Marker::NotInRegistry),
        ));
    }

    table.print();
}

fn will_act(action: &Action, state: &State, e: &Entry) -> bool {
    let installed = state.get_package(&e.name);

    match action {
        Action::Remove => installed.is_some(),
        Action::Sync | Action::Install => {
            installed.is_none_or(|p| p.version != e.source.purl.version)
        }
    }
}

fn marker_for(action: &Action, state: &State, e: &Entry) -> Option<Marker> {
    let installed = state.get_package(&e.name);

    match action {
        Action::Remove => installed.is_none().then(|| action.marker()),

        Action::Sync => installed
            .is_some_and(|p| p.version == e.source.purl.version)
            .then(|| action.marker()),

        Action::Install => match installed {
            Some(p) if p.version == e.source.purl.version => Some(action.marker()),
            Some(_) => Some(Marker::NotSynced),
            None => None,
        },
    }
}

// Header + package table, shared by every action.
fn print_plan(
    pkgs: &[Entry],
    orphaned: &[String],
    state: &State,
    action: &Action,
    action_count: usize,
) {
    header!(
        "Packages to be {} ({}):\n",
        action.past_participle(),
        action_count
    );

    list_entries(pkgs, orphaned, state, action.to_display(), |e| {
        marker_for(action, state, e)
    });
}

fn confirm(action: &Action, yes: bool) -> bool {
    confirm_action(&format!("Proceed with {}?", action.noun()), yes)
}

/// Sync's table: Name / Current / Registry, no Source column.
/// A synced row has no registry value (rendered as the placeholder) and a `Synced` marker.
fn print_sync_table(entries: &[Entry], state: &State, needs_sync: impl Fn(&Entry) -> bool) {
    let mut table = Table::new()
        .column("Name", 15)
        .column("Current", 15)
        .column("Registry", 8);

    for e in entries {
        let synced = !needs_sync(e);

        let current = state
            .get_package(&e.name)
            .map(|p| p.version.clone())
            .unwrap_or_else(|| "?".into());

        let registry = (!synced).then(|| e.source.purl.version.clone());

        table.push_row(
            Row::new([
                e.name.as_str().into(),
                current.cyan().into(),
                registry.map(|v| v.green()).into(),
            ])
            .marker(synced.then_some(Marker::Synced)),
        );
    }

    table.print();
}

// TODO: revise all subcommands and change to not print a newline before command data
pub fn accepted_sync(
    entries: &[Entry],
    state: &State,
    yes: bool,
    has_pending_version: bool, // pending = new registry version to be installed
    same_version: bool, // same version as current one, either by not having a pending version or typing the same one there
) -> AcceptSync {
    let action = Action::Sync;
    let needs_sync = |e: &Entry| !action.should_skip(state, e);
    let action_count = entries.iter().filter(|e| needs_sync(e)).count();

    // has no action on packages (all of them are synced with the target version)
    if action_count == 0 {
        if has_pending_version && !same_version {
            eprintln!();

            if entries.is_empty() {
                end!("No packages to sync.");
            } else {
                end!("No packages need to be synced with this registry version.");
            }

            return if confirm(&action, yes) {
                AcceptSync::YesNoPackages
            } else {
                AcceptSync::No
            };
        }

        match entries.len() {
            0 => end!("There are no packages to be synced."),
            1 => end!("The package is already synced."),
            n => end!("All {} packages are already synced.", n),
        }

        // version is same and no packages to sync. nothing to ask, bail out
        return AcceptSync::No;
    }

    // show current version if the user has no pending version to install
    if !has_pending_version {
        let (version, is_latest) = current_registry_version(state);
        start!(
            "Current registry version is {}.{}",
            version.quote(),
            latest_marker(is_latest)
        );
    }

    header!(
        "Packages to be {} ({}):\n",
        action.past_participle(),
        action_count
    );

    print_sync_table(entries, state, needs_sync);

    // version may be different, but with packages to sync. needs confirmation either way
    if confirm(&action, yes) {
        AcceptSync::YesWithPackages
    } else {
        AcceptSync::No
    }
}

pub fn accepted_action(
    pkgs: &[Entry],
    orphaned: &[String],
    yes: bool,
    action: &Action,
    state: &State,
    output: &[PathBuf],
) -> bool {
    let action_count = pkgs.iter().filter(|e| will_act(action, state, e)).count();

    if action_count == 0 {
        match pkgs.len() {
            0 => end!("There are no packages to be {}.", action.past_participle()),
            1 => end!("The package is already {}.", action.past_participle()),
            n => end!(
                "All {} packages are already {}.",
                n,
                action.past_participle()
            ),
        }

        return false;
    }

    print_plan(pkgs, orphaned, state, action, action_count);

    if !output.is_empty() {
        step!(
            "{} to link the executables: {}.",
            plural(output.len(), "Directory", "Directories"),
            output
                .iter()
                .map(|path| path.display().quote().to_string())
                .collect::<Vec<_>>()
                .join(", ")
        );
    }

    confirm(action, yes)
}

pub fn list_release_tags(tags: &[String], current: &str, page: u32) {
    let mut table = Table::new().column("Tag", table::LONG_COL);

    for (i, tag) in tags.iter().enumerate() {
        let is_latest = page <= 1 && i == 0;
        let is_installed = tag == current;

        let cell: Cell = match (is_latest, is_installed) {
            (_, true) => tag.green().into(),
            (true, false) => tag.cyan().into(),
            (false, false) => tag.as_str().into(),
        };

        let markers = [
            (is_latest, Marker::Latest),
            (is_installed, Marker::Installed),
        ]
        .into_iter()
        .filter_map(|(on, m)| on.then_some(m));

        table.push_row(Row::new([cell]).markers(markers));
    }

    table.print();
}

pub fn current_registry_version(state: &State) -> (&str, bool) {
    let is_latest = registry::fetch_latest_release()
        .map(|r| r.tag == state.registry_tag)
        .unwrap_or(false);

    (&state.registry_tag, is_latest)
}

pub fn selection_error(a: Action) -> OperationResult {
    error!(
        "Specify {} / {} or one or more package names to {}.",
        "-a".quote(),
        "--all".quote(),
        a.verb_base(),
    );

    OperationResult::Failure
}

pub fn latest_marker(is_latest: bool) -> String {
    if is_latest {
        format!(" {}", Marker::Latest.render())
    } else {
        String::new()
    }
}

fn installed_marker(is_installed: bool) -> String {
    if is_installed {
        format!(" {}", Marker::Installed.render())
    } else {
        String::new()
    }
}

pub fn installed_names(state: &State) -> Vec<String> {
    state.names().cloned().collect()
}

pub fn resolve_selection(state: &State, selection: PackageSelection) -> Vec<String> {
    match selection {
        PackageSelection::Specific(items) => items,
        PackageSelection::All => installed_names(state),
    }
}

// this gets a registry release from the string passed in.
pub fn resolve_release(version: ReleaseVersion) -> anyhow::Result<DownloadedRelease> {
    let release = registry::fetch_release(version)?;
    let bytes = registry::fetch_registry_bytes_from_release(&release)?;

    Ok(DownloadedRelease {
        release,
        bytes,
        is_latest: version.is_latest(),
    })
}

// returns true if the current version is the one you want to install
pub fn announce_pending_version(release: &Release, is_latest: bool, state: &State) -> bool {
    let is_installed = release.tag == state.registry_tag;

    if is_installed {
        end!("Version already installed; no need for re-installation.")
    } else {
        start!(
            "Version to be set for registry: {}{}{}",
            release.tag.quote(),
            latest_marker(is_latest),
            installed_marker(is_installed)
        );
    }

    is_installed
}

pub fn commit_registry(release: Release, bytes: &[u8], state: &mut State) -> OperationResult {
    if let Err(e) = registry::write_registry_to_disk(bytes) {
        end_error!("Cannot save new registry: {e}");
        return OperationResult::Failure;
    }

    state.registry_tag = release.tag;

    if let Err(e) = state.save() {
        end_error!("Cannot save updated state: {e}");
        return OperationResult::Failure;
    }

    end!("Registry version set successfully.");
    OperationResult::Success
}

pub fn canonicalize_all(paths: &[PathBuf]) -> Option<Vec<PathBuf>> {
    let mut out = Vec::with_capacity(paths.len());
    let mut failed = false;

    for p in paths {
        match p.canonicalize() {
            Ok(path) => out.push(path),
            Err(e) => {
                end!("{}: {}", p.display(), e);
                failed = true;
            }
        }
    }

    if failed { None } else { Some(out) }
}
