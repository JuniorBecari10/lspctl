/// `--> message`: major step marker. arrow is green. writes a '\n' before it.
#[macro_export]
macro_rules! step {
    ($($arg:tt)*) => {
        eprintln!();
        $crate::start!($($arg)*);
    };
}

/// `--> message`: marks the start of an operation. arrow is green.
#[macro_export]
macro_rules! start {
    ($($arg:tt)*) => {
        eprintln!(
            " {} {}",
            colored::Colorize::bold(colored::Colorize::green("-->")),
            format_args!($($arg)*)
        )
    };
}

/// `    message`: plain sub-detail under a step, no marker, indented.
#[macro_export]
macro_rules! note {
    ($($arg:tt)*) => {
        eprintln!("     {}", format_args!($($arg)*))
    };
}

/// `--> message`: end marker for a step. arrow is blue.
#[macro_export]
macro_rules! end {
    ($($arg:tt)*) => {
        eprintln!(
            " {} {}",
            colored::Colorize::bold(colored::Colorize::blue("-->")),
            format_args!($($arg)*)
        )
    };
}

/// `--> message`: end marker for a step that didn't end well. arrow is red.
#[macro_export]
macro_rules! end_error {
    ($($arg:tt)*) => {
        eprintln!(
            " {} {}",
            colored::Colorize::bold(colored::Colorize::red("-->")),
            format_args!($($arg)*)
        )
    };
}

/// `error: message`: always to stderr, red + bold prefix.
#[macro_export]
macro_rules! error {
    ($($arg:tt)*) => {
        eprintln!(
            "{} {}",
            colored::Colorize::bold(colored::Colorize::red("error:")),
            format_args!($($arg)*)
        )
    };
}

/// `error!`, but ends the program.
#[macro_export]
macro_rules! fatal {
    ($($arg:tt)*) => {{
        error!($($arg)*);

        if let Err(e) = $crate::disk::give_root_dir_to_user() {
            error!("Error while trying to give root directory to user: {}", e);
        }

        std::process::exit(1)
    }};
}

/// ` * message`: footer, usually at the end of a list.
#[macro_export]
macro_rules! footer {
    ($($arg:tt)*) => {
        eprintln!();
        $crate::header!($($arg)*);
    };
}

/// ` * message`: header, usually at the start of a list.
#[macro_export]
macro_rules! header {
    ($($arg:tt)*) => {
        eprintln!(
            " {} {}",
            colored::Colorize::bold(colored::Colorize::blue("*")),
            format_args!($($arg)*)
        )
    };
}
