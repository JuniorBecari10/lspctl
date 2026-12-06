#![allow(unused)]

pub mod asset;
mod manager;
mod util;

use std::{
    collections::HashMap,
    path::{Path, PathBuf},
};

use crate::{
    operations::util::{Output, OutputMode},
    paths,
    registry::model::{Build, PackageManager, ResolvedDownloads, ResolvedEntry},
    state::Links,
};

pub fn link_manager(
    entry: &ResolvedEntry,
    manager: PackageManager,
    pkg_path: &Path,
    tmp_pkg_path: &Path,
    output: Output<'_>,
) -> anyhow::Result<HashMap<String, Links>> {
    let hash_map = entry.bin.clone().unwrap_or_default();
    let bins = hash_map.keys().map(String::as_str).collect();

    match manager {
        PackageManager::Npm => manager::link_npm(bins, pkg_path, output),
        PackageManager::PyPI => manager::link_pypi(bins, pkg_path, output),

        PackageManager::Go | PackageManager::Cargo | PackageManager::Opam => {
            manager::link_bin(bins, pkg_path, output)
        }

        PackageManager::Gem => manager::link_gem(bins, pkg_path, output),
        PackageManager::Composer => manager::link_composer(bins, pkg_path, output),
        PackageManager::LuaRocks => manager::link_luarocks(bins, pkg_path, tmp_pkg_path, output),
        PackageManager::NuGet => manager::link_root(bins, pkg_path, output),
    }
}

pub fn link_asset_and_download(
    entry: &ResolvedEntry,
    pkg_path: &Path,
    output: Output<'_>,
) -> anyhow::Result<HashMap<String, Links>> {
    let mut map = HashMap::new();

    for (name, value) in entry.bin.iter().flatten() {
        let get_target = |dir_or_file: &Path| {
            let bin = output.mode.join_if_dir(dir_or_file, name);
            asset::get_target(name, value, &bin, pkg_path)
        };

        let bin = get_target(&paths::bin_dir())?;
        let mut links = output
            .output
            .iter()
            .map(|dir_or_file| get_target(dir_or_file))
            .collect::<anyhow::Result<Vec<_>>>()?;

        links.push(bin);
        map.insert(name.clone(), links);
    }

    Ok(map)
}

pub fn link_build(
    entry: &ResolvedEntry,
    build: &Build,
    pkg_path: &Path,
    output: Output<'_>,
) -> anyhow::Result<HashMap<String, Links>> {
    anyhow::bail!("todo")
}
