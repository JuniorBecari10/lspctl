use std::path::PathBuf;

use bitflags::bitflags;
use clap::{Args, Subcommand, ValueEnum};

// TODO: add edit subcommand, to add and remove links etc.
// rename packages?
#[derive(Subcommand, Debug)]
pub enum PackageSubcommand {
    /// Install packages
    #[command(alias = "i")]
    Install(InstallArgs),

    /// Remove packages
    #[command(alias = "r", alias = "rm")]
    Remove(RemoveArgs),

    /// List all packages or installed ones
    #[command(alias = "l")]
    List(ListArgs),

    /// Search all packages or installed ones
    #[command(alias = "s")]
    Search(SearchArgs),

    /// Get more information about packages
    Info(InfoArgs),
}

// TODO: add '--all' here?
#[derive(Args, Debug)]
pub struct InstallArgs {
    /// List of packages to install
    #[arg(required = true, num_args = 1..)]
    pub pkgs: Vec<String>,

    /// Install without confirmation prompts
    #[arg(short, long)]
    pub yes: bool,

    /// Directories to also link the executables into (repeatable)
    #[arg(short, long, value_name = "DIR")]
    pub output: Vec<PathBuf>,
}

#[derive(Args, Debug)]
pub struct RemoveArgs {
    /// List of packages to remove
    #[arg(conflicts_with = "all")]
    pub pkgs: Vec<String>,

    /// Remove all installed packages
    #[arg(short, long)]
    pub all: bool,

    /// Remove without confirmation prompts
    #[arg(short, long)]
    pub yes: bool,
}

// TODO: add flags to only show some properties, like bins, versions..
#[derive(Args, Debug)]
pub struct ListArgs {
    /// List installed packages instead
    #[arg(short, long)]
    pub installed: bool,

    /// Write more info when listing; this will write more than one line per package
    #[arg(short, long)]
    pub verbose: bool,
}

#[derive(ValueEnum, Clone, Copy, Debug, PartialEq, Eq)]
pub enum SearchFilter {
    Name,
    Version,
    #[value(alias = "desc")]
    Description,
    License,
    #[value(alias = "lang")]
    Language,
    Category,
    Source,
}

#[derive(Args, Debug)]
pub struct SearchArgs {
    /// The regex pattern to search
    #[arg(required = true)]
    pub pattern: String,

    /// Fields to search; matches if the pattern matches any of the given fields.
    /// Defaults to 'name' if omitted.
    #[arg(short, long, value_enum, num_args = 1..)]
    pub filters: Vec<SearchFilter>,

    /// List installed packages instead
    #[arg(short, long)]
    pub installed: bool,

    /// Write more info when listing; this will write more than one line per package
    #[arg(short, long)]
    pub verbose: bool,
}

pub enum ShowFilters {
    All,
    Options(ShowFilterOptions),
}

bitflags! {
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub struct ShowFilterOptions: u8 {
        const BINS     = 1 << 0;
        const VERSIONS = 1 << 1;
    }
}

#[derive(Args, Debug)]
pub struct InfoArgs {
    /// List of packages to list information about
    #[arg(required = true)]
    pub pkgs: Vec<String>,
}

#[derive(Args, Debug)]
pub struct DeleteArgs {
    #[command(subcommand)]
    pub command: DeleteSubcommand,

    #[command(flatten)]
    pub flags: DeleteFlags,
}

#[derive(Subcommand, Debug)]
pub enum DeleteSubcommand {
    /// Delete the lockfile in case of a deadlock
    Lockfile,

    /// Delete every data related to lspctl
    All,
}

#[derive(Args, Debug)]
pub struct DeleteFlags {
    /// Delete without confirmation prompts
    #[arg(short, long)]
    pub yes: bool,
}

#[derive(Subcommand, Debug)]
pub enum RegistrySubcommand {
    /// Set the registry version with optional package syncing
    #[command(alias = "sv")]
    SetVersion(RegistrySetVersionArgs),

    /// Sync packages to registry
    #[command(alias = "s", alias = "sy")]
    Sync(RegistrySyncArgs),

    /// Print currently installed registry
    #[command(alias = "c")]
    Current,

    /// List available registry versions
    #[command(alias = "l")]
    List(RegistryListArgs),
}

#[derive(Args, Debug)]
pub struct RegistrySetVersionArgs {
    /// Version to set the registry to (or 'latest')
    pub version: String,

    /// Perform action without confirmation prompts
    #[arg(short, long)]
    pub yes: bool,
}

#[derive(Args, Debug)]
pub struct RegistrySyncArgs {
    /// Version to set the registry to (or 'latest'). Leave blank to sync to current version
    #[arg(short, long)]
    pub version: Option<String>,

    #[command(flatten)]
    pub selection: PackageSelectionArgs,

    /// Sync without confirmation prompts
    #[arg(short, long)]
    pub yes: bool,
}

#[derive(Args, Debug)]
pub struct RegistryListArgs {
    /// Page number of the list
    #[arg(short, long, default_value_t = 1)]
    pub page: u32,
}

// ---

#[derive(Args, Debug)]
pub struct PackageSelectionArgs {
    /// List of packages to sync with the new registry
    #[arg(conflicts_with = "all")]
    pub pkgs: Vec<String>,

    /// Sync all installed packages
    #[arg(short, long)]
    pub all: bool,
}
