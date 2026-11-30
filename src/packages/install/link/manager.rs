use anyhow::Context;

use crate::{
    disk,
    log::Format,
    operations::util::OutputMode,
    packages::{install::link::asset::write_shim, link::util},
    paths,
    state::Links,
};
use std::{
    collections::HashMap,
    fs,
    path::{Path, PathBuf},
};

// this places a link/shim in lspctl/bin and in the list of directories passed in
// output may be a list of files, as in a sync operation, but that should be handled by 'place',
// which receives output_mode from this function.
fn link_with(
    bins: &[&str],
    bin_path: &Path, // the actual binary location
    output: &[PathBuf],
    output_mode: OutputMode,
    place: impl Fn(&str, &Path, &Path, OutputMode) -> anyhow::Result<PathBuf>, // (name, source, target_dir / file, output_mode)
) -> anyhow::Result<HashMap<String, Links>> {
    let files = disk::list_files(bin_path)?;
    let bin_dir = paths::bin_dir();
    let mut map = HashMap::new();

    for file in files {
        let name = file
            .file_name()
            .map(|s| s.to_string_lossy().into_owned())
            .ok_or_else(|| anyhow::anyhow!("Invalid file path: {}", file.display().quote()))?;

        if !bins.contains(&name.as_str()) {
            continue; // binary not in the registry; skip it.
        }

        // link in lspctl/bin
        let bin = place(&name, &file, &bin_dir, OutputMode::Directory)?;

        // link in outputs
        let mut links = output
            .iter()
            .map(|dir_or_file| place(&name, &file, dir_or_file, output_mode))
            .collect::<anyhow::Result<Vec<_>>>()?;

        links.push(bin);
        map.insert(name, links);
    }

    Ok(map)
}

// TODO: join output and output_mode in a single struct called Output
fn link(
    bins: &[&str],
    bin_path: &Path,
    output: &[PathBuf],
    output_mode: OutputMode,
) -> anyhow::Result<HashMap<String, Links>> {
    link_with(
        bins,
        bin_path,
        output,
        output_mode,
        |name, file, dir, output_mode| {
            let target = output_mode.join_if_dir(dir, name);

            // TODO: test with more than one package at once
            disk::link_files(file, &target)?;
            Ok(target)
        },
    )
}

// ---

pub fn link_npm(
    bins: Vec<&str>,
    pkg_path: &Path,
    output: &[PathBuf],
    output_mode: OutputMode,
) -> anyhow::Result<HashMap<String, Links>> {
    link(
        &bins,
        &pkg_path.join("node_modules").join(".bin"),
        output,
        output_mode,
    )
}

// all package managers that use plain /bin
pub fn link_bin(
    bins: Vec<&str>,
    pkg_path: &Path,
    output: &[PathBuf],
    output_mode: OutputMode,
) -> anyhow::Result<HashMap<String, Links>> {
    link(&bins, &pkg_path.join("bin"), output, output_mode)
}

// all package managers that put binaries at the root folder
pub fn link_root(
    bins: Vec<&str>,
    pkg_path: &Path,
    output: &[PathBuf],
    output_mode: OutputMode,
) -> anyhow::Result<HashMap<String, Links>> {
    link(&bins, pkg_path, output, output_mode)
}

// Gem packages need shims to isolate a Ruby environment
pub fn link_gem(
    bins: Vec<&str>,
    pkg_path: &Path,
    output: &[PathBuf],
    output_mode: OutputMode,
) -> anyhow::Result<HashMap<String, Links>> {
    let bin_dir = pkg_path.join("bin");
    let gem_home = pkg_path.to_string_lossy().into_owned();

    link_with(
        &bins,
        &bin_dir,
        output,
        output_mode,
        |name, file, dir, output_mode| {
            write_shim(
                &output_mode.join_if_dir(dir, name),
                "ruby",
                &[],
                file,
                &[("GEM_HOME", &gem_home), ("GEM_PATH", &gem_home)],
            )
        },
    )
}

pub fn link_pypi(
    bins: Vec<&str>,
    pkg_path: &Path,
    output: &[PathBuf],
    output_mode: OutputMode,
) -> anyhow::Result<HashMap<String, Links>> {
    let scripts_dir = if cfg!(windows) { "Scripts" } else { "bin" };
    let bin_dir = pkg_path.join(scripts_dir);

    let python_bin = if cfg!(windows) {
        "python.exe"
    } else {
        "python3"
    };

    let interpreter = bin_dir.join(python_bin).to_string_lossy().into_owned();

    link_with(
        &bins,
        &bin_dir,
        output,
        output_mode,
        |name, file, dir, output_mode| {
            write_shim(
                &output_mode.join_if_dir(dir, name),
                &interpreter,
                &[],
                file,
                &[],
            )
        },
    )
}

pub fn link_luarocks(
    bins: Vec<&str>,
    pkg_path: &Path,
    staging_path: &Path,
    output: &[PathBuf],
    output_mode: OutputMode,
) -> anyhow::Result<HashMap<String, Links>> {
    let bin_dir = pkg_path.join("bin");

    util::rewrite_embedded_paths(&bin_dir, staging_path, pkg_path)?;
    link(&bins, &bin_dir, output, output_mode)
}

pub fn link_composer(
    bins: Vec<&str>,
    pkg_path: &Path,
    output: &[PathBuf],
    output_mode: OutputMode,
) -> anyhow::Result<HashMap<String, Links>> {
    link(
        &bins,
        &pkg_path.join("vendor").join("bin"),
        output,
        output_mode,
    )
}
