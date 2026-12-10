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
use clap::{
    Parser, Subcommand,
    builder::{
        Styles,
        styling::{AnsiColor, Effects},
    },
};

fn styles() -> Styles {
    Styles::styled()
        .header(AnsiColor::Green.on_default() | Effects::BOLD)
        .usage(AnsiColor::Green.on_default() | Effects::BOLD)
        .literal(AnsiColor::Cyan.on_default() | Effects::BOLD)
        .placeholder(AnsiColor::Blue.on_default())
        .error(AnsiColor::Red.on_default() | Effects::BOLD)
        .valid(AnsiColor::Green.on_default())
        .invalid(AnsiColor::Yellow.on_default())
}

#[derive(Parser)]
#[command(
    name = consts::APP_NAME,
    before_help = consts::BANNER,
    version = consts::APP_VERSION,
    about = consts::APP_DESC,
    styles = styles(),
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

    /// Sync packages to registry
    #[command(alias = "sy")]
    Sync(RegistrySyncArgs),

    /// Deletion-related utilities
    #[command(alias = "d", alias = "del")]
    Delete(DeleteArgs),

    /// Interact with packages
    #[command(subcommand)]
    #[command(alias = "p", alias = "pkg")]
    Package(PackageSubcommand),

    /// Interact with the registry
    #[command(subcommand)]
    #[command(alias = "reg")]
    Registry(RegistrySubcommand),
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
