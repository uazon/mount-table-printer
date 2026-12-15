//! mounts: print mounted filesystems filtered by type and options.

mod filter;
mod parse;

use std::env;
use std::fs;
use std::io::{self, Write};
use std::process::ExitCode;

use filter::{split_list, Filter};
use parse::{parse_table, MountEntry};

const USAGE: &str = "\
mounts - print mounted filesystems filtered by type and options

usage: mounts [options]

  --type LIST          keep rows whose filesystem type is in LIST
  --exclude-type LIST  drop rows whose filesystem type is in LIST
  --option NAME        require every listed mount option (repeatable)
  --any-option NAME    require at least one listed mount option (repeatable)
  --source TEXT        keep rows whose source contains TEXT
  --file PATH          read a mount table from PATH (default /proc/mounts)
  --help               print this text
";

struct Options {
    filter: Filter,
    file: String,
}

enum Command {
    Run(Options),
    Help,
}

fn next_value<I: Iterator<Item = String>>(it: &mut I, name: &str) -> Result<String, String> {
    it.next().ok_or_else(|| format!("{name} needs a value"))
}

fn parse_args<I: Iterator<Item = String>>(mut it: I) -> Result<Command, String> {
    let mut opts = Options {
        filter: Filter::default(),
        file: String::from("/proc/mounts"),
    };
    while let Some(arg) = it.next() {
        match arg.as_str() {
            "--type" => {
                let value = next_value(&mut it, "--type")?;
                opts.filter.types.extend(split_list(&value));
            }
            "--exclude-type" => {
                let value = next_value(&mut it, "--exclude-type")?;
                opts.filter.exclude_types.extend(split_list(&value));
            }
            "--option" => {
                let value = next_value(&mut it, "--option")?;
                opts.filter.all_options.extend(split_list(&value));
            }
            "--any-option" => {
                let value = next_value(&mut it, "--any-option")?;
                opts.filter.any_options.extend(split_list(&value));
            }
            "--source" => {
                opts.filter.source_contains = Some(next_value(&mut it, "--source")?);
            }
            "--file" => {
                opts.file = next_value(&mut it, "--file")?;
            }
            "--help" | "-h" => return Ok(Command::Help),
            other => return Err(format!("unknown argument {other}")),
        }
    }
    Ok(Command::Run(opts))
}

fn render(entry: &MountEntry) -> String {
    format!(
        "{} on {} type {} ({})",
        entry.source,
        entry.target,
        entry.fstype,
        entry.options.join(",")
    )
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let command = match parse_args(args.into_iter()) {
        Ok(command) => command,
        Err(message) => {
            eprintln!("mounts: {message}");
            eprintln!("try `mounts --help`");
            return ExitCode::from(2);
        }
    };
    let Options { filter, file } = match command {
        Command::Help => {
            print!("{USAGE}");
            return ExitCode::SUCCESS;
        }
        Command::Run(opts) => opts,
    };
    let text = match fs::read_to_string(&file) {
        Ok(text) => text,
        Err(err) => {
            eprintln!("mounts: cannot read {file}: {err}");
            return ExitCode::from(1);
        }
    };
    let (entries, errors) = parse_table(&text);
    for error in &errors {
        eprintln!("mounts: line {}: {}", error.line, error.reason);
    }
    let stdout = io::stdout();
    let mut out = io::BufWriter::new(stdout.lock());
    let mut shown = 0usize;
    for entry in &entries {
        if filter.matches(entry) {
            if writeln!(out, "{}", render(entry)).is_err() {
                return ExitCode::from(1);
            }
            shown += 1;
        }
    }
    let _ = out.flush();
    if shown == 0 {
        return ExitCode::from(3);
    }
    ExitCode::SUCCESS
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(args: &[&str]) -> Result<Command, String> {
        parse_args(args.iter().map(|value| value.to_string()))
    }

    #[test]
    fn collects_repeated_types() {
        match run(&["--type", "ext4", "--type", "xfs,btrfs"]).unwrap() {
            Command::Run(opts) => assert_eq!(opts.filter.types, ["ext4", "xfs", "btrfs"]),
            Command::Help => panic!("unexpected help output"),
        }
    }

    #[test]
    fn default_file_is_proc_mounts() {
        match run(&[]).unwrap() {
            Command::Run(opts) => assert_eq!(opts.file, "/proc/mounts"),
            Command::Help => panic!("unexpected help output"),
        }
    }

    #[test]
    fn missing_value_is_an_error() {
        assert!(run(&["--file"]).is_err());
    }

    #[test]
    fn unknown_flag_is_an_error() {
        assert!(run(&["--nope"]).is_err());
    }

    #[test]
    fn render_uses_mount_notation() {
        let entry = parse::parse_line("/dev/sdb1 /data xfs rw,noatime 0 0").unwrap();
        assert_eq!(render(&entry), "/dev/sdb1 on /data type xfs (rw,noatime)");
    }
}
