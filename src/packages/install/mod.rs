#![allow(unused)]

pub mod link;
mod util;

use std::{
    collections::HashMap,
    fs,
    path::{Path, PathBuf},
};

use colored::Colorize;

use crate::{
    disk,
    log::Format,
    note,
    operations::util::OutputMode,
    paths,
    registry::model::{
        self, Asset, Build, PackageManager, ResolvedDownloads, ResolvedEntry, ResolvedVariant,
    },
    state::{Links, State},
};

// TODO: test installation (and sync) with a registry so old that it doesn't even have it listed
pub fn install(
    entry: &ResolvedEntry,
    state: &mut State,
    output: &[PathBuf],
    output_mode: OutputMode,
) -> anyhow::Result<()> {
    let name_path = model::util::sanitize_path_component(&entry.name);

    let tmp_pkg_path = paths::tmp_package_dir(&name_path);
    fs::create_dir_all(&tmp_pkg_path)?;

    // install in tmp and move it to the definitive folder
    install_by_variant(entry, &tmp_pkg_path)?;
    util::commit_package(&name_path, state.get_package(&name_path))?;

    // make links in bin and add the entry to state
    let bins = make_links(
        entry,
        &paths::package_dir(&name_path),
        &tmp_pkg_path,
        output,
        output_mode,
    )?;

    state.add_entry(
        entry,
        bins,
        entry.bin.iter().flat_map(|b| b.keys()).cloned().collect(),
    );
    Ok(())
}

fn install_by_variant(entry: &ResolvedEntry, tmp_pkg_path: &Path) -> anyhow::Result<()> {
    match &entry.source.variant {
        ResolvedVariant::PackageManager {
            manager,
            extra_packages,
        } => install_manager(entry, *manager, extra_packages, tmp_pkg_path),

        ResolvedVariant::Asset(asset) => install_asset(entry, asset, tmp_pkg_path),
        ResolvedVariant::Download(downloads) => install_download(entry, downloads, tmp_pkg_path),
        ResolvedVariant::Build(build) => install_build(entry, build, tmp_pkg_path),
    }
}

fn make_links(
    entry: &ResolvedEntry,
    pkg_path: &Path,
    tmp_pkg_path: &Path,
    output: &[PathBuf],
    output_mode: OutputMode,
) -> anyhow::Result<HashMap<String, Links>> {
    match &entry.source.variant {
        ResolvedVariant::PackageManager {
            manager,
            extra_packages: _,
        } => link::link_manager(entry, *manager, pkg_path, tmp_pkg_path, output, output_mode),

        ResolvedVariant::Asset(_) => {
            link::link_asset_and_download(entry, pkg_path, output, output_mode)
        }

        ResolvedVariant::Download(_) => {
            link::link_asset_and_download(entry, pkg_path, output, output_mode)
        }

        ResolvedVariant::Build(build) => link::link_build(entry, build, pkg_path, output),
    }
}

// ---

// the job of these functions is to perform the work to
// make the package sit in the tmp folder in the correct folder structure: name / data.
// the rest (make links, move to definitive folder and update state) is handled by the functions above.

fn install_manager(
    entry: &ResolvedEntry,
    manager: PackageManager,
    extra_packages: &[String],
    tmp_pkg_path: &Path,
) -> anyhow::Result<()> {
    let commands = util::get_install_commands(
        manager,
        &entry.source.purl.qualified_package_name(),
        &entry.source.purl.version,
        extra_packages,
        tmp_pkg_path,
    );

    for command in commands {
        util::run_command(command, tmp_pkg_path)?;
    }

    Ok(())
}

fn install_asset(entry: &ResolvedEntry, asset: &Asset, tmp_pkg_path: &Path) -> anyhow::Result<()> {
    fs::create_dir_all(tmp_pkg_path)?;

    for file_spec in &asset.files {
        let (source, dest) = util::parse_file_spec(file_spec);

        note!("File: {}", source.quote());
        let mut scratch = disk::new_temp()?;
        disk::download_file(
            &link::asset::github_url(&entry.source, source),
            scratch.as_file_mut(),
        )?;

        util::move_or_extract(scratch.path(), source, dest, tmp_pkg_path)?;
    }

    Ok(())
}

fn install_download(
    entry: &ResolvedEntry,
    downloads: &ResolvedDownloads,
    tmp_pkg_path: &Path,
) -> anyhow::Result<()> {
    match downloads {
        // All OpenVSX-related packages
        ResolvedDownloads::Simple { file } => {
            util::install_openvsx(file, &entry.source.purl, tmp_pkg_path)
        }

        // Generic ones
        ResolvedDownloads::Detailed(download) => {
            for (local_name, url) in &download.files {
                util::download_and_move(url, local_name, tmp_pkg_path)?;
            }

            Ok(())
        }
    }
}

fn install_build(entry: &ResolvedEntry, build: &Build, tmp_pkg_path: &Path) -> anyhow::Result<()> {
    anyhow::bail!("todo")
}
