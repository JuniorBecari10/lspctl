use std::path::PathBuf;

use crate::{
    operations::util::OutputMode,
    packages,
    registry::{
        model::{Entry, Platform},
        resolver,
    },
    state::State,
};

pub fn install_pkg(
    e: Entry,
    host: &Platform,
    state: &mut State,
    output: &[PathBuf],
) -> anyhow::Result<()> {
    install(e, host, state, output, OutputMode::Directory)
}

// this function has some extra arguments for it to be accepted in 'run_action' despite not using them
pub fn remove_pkg(
    e: Entry,
    _host: &Platform,
    state: &mut State,
    _o: &[PathBuf],
) -> anyhow::Result<()> {
    remove(&e.name, state)
}

// remove and install it again
pub fn sync_pkg(
    e: Entry,
    host: &Platform,
    state: &mut State,
    output: &[PathBuf],
) -> anyhow::Result<()> {
    // remove(&e.name, state)?; // should we remove, since this will leave a half-state if an error occurs?
    install(e, host, state, output, OutputMode::File)
}

// ---

// this mutates and writes state down
pub fn install(
    e: Entry,
    host: &Platform,
    state: &mut State,
    output: &[PathBuf],
    output_mode: OutputMode,
) -> anyhow::Result<()> {
    let entry = resolver::resolve_entry(e, host)?;
    packages::install(&entry, state, output, output_mode)?;

    state.save()
}

pub fn remove(name: &str, state: &mut State) -> anyhow::Result<()> {
    packages::remove(name, state)?;
    state.save()
}
