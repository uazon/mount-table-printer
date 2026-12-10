//! mounts: print mounted filesystems filtered by type and options.

use std::process::ExitCode;

const USAGE: &str = "\
mounts - print mounted filesystems filtered by type and options

usage: mounts [options]
";

fn main() -> ExitCode {
    print!("{USAGE}");
    ExitCode::SUCCESS
}
