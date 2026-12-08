use crate::{
    consts,
    operations::{
        self,
        model::{
            DeleteArgs, DeleteSubcommand, InfoArgs, InstallArgs, ListArgs, OperationResult,
            PackageSubcommand, RegistrySubcommand, RegistrySyncArgs, RemoveArgs, SearchArgs,
        },
    },
};
use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(
    name = consts::APP_NAME,
    before_help = consts::BANNER,
    version = consts::APP_VERSION,
    about = consts::APP_DESC,
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

// TODO: add recover command
// add tui command
// add fix command, which just runs what runs on every startup and some things: clean obsolete data and try to fix some issues,
// like if the state file is invalid, suggest cleaning everything and reinstalling every package?
// add info-installed command, which shows the package(s)' name and install time and their links (add / remove links after install)
// also allow renaming links (unsafe operation; warn the user)
#[derive(Subcommand)]
enum Command {
    /// Interact with packages
    #[command(subcommand)]
    #[command(visible_alias = "p", visible_alias = "pkg")]
    Package(PackageSubcommand),

    /// Install packages
    #[command(visible_alias = "i")]
    Install(InstallArgs),

    /// Remove packages
    #[command(visible_alias = "r", visible_alias = "rm")]
    Remove(RemoveArgs),

    /// List all packages or installed ones
    #[command(visible_alias = "l")]
    List(ListArgs),

    /// Search all packages or installed ones
    #[command(visible_alias = "s")]
    Search(SearchArgs),

    /// Get more information about packages
    Info(InfoArgs),

    /// Deletion-related utilities
    #[command(visible_alias = "d", visible_alias = "del")]
    Delete(DeleteArgs),

    /// Interact with the registry
    #[command(subcommand)]
    #[command(visible_alias = "reg")]
    Registry(RegistrySubcommand),

    /// Sync packages to registry
    #[command(visible_alias = "sy")]
    Sync(RegistrySyncArgs),
}

pub fn cli() -> OperationResult {
    match Cli::parse().command {
        // aliases
        Command::Install(args) => operations::install(args),
        Command::Remove(args) => operations::remove(args),
        Command::List(args) => operations::list(args),
        Command::Search(args) => operations::search(args),
        Command::Info(args) => operations::info(args),
        Command::Sync(args) => operations::registry_sync(args),

        Command::Package(pkg) => match pkg {
            PackageSubcommand::Install(args) => operations::install(args),
            PackageSubcommand::Remove(args) => operations::remove(args),
            PackageSubcommand::List(args) => operations::list(args),
            PackageSubcommand::Search(args) => operations::search(args),
            PackageSubcommand::Info(args) => operations::info(args),
        },

        Command::Delete(DeleteArgs { command, flags }) => match command {
            DeleteSubcommand::Lockfile => operations::delete_lockfile(flags),
            DeleteSubcommand::All => operations::delete_all(flags),
        },

        Command::Registry(subcommand) => match subcommand {
            RegistrySubcommand::SetVersion(args) => operations::registry_set_version(args),
            RegistrySubcommand::Sync(args) => operations::registry_sync(args),
            RegistrySubcommand::Current => operations::registry_current(),
            RegistrySubcommand::List(args) => operations::registry_list(args),
        },
    }
}
