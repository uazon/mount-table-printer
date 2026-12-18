# mount-table-printer

`mounts` reads a mount table and prints the rows that survive a small set of
filters. It exists because `mount | grep` breaks on escaped spaces and gives no
way to require several options at once.

## What it does

- Reads `/proc/mounts` by default, or any file passed with `--file`.
- Expands octal escapes such as `\040` and `\011` before matching and printing.
- Filters by filesystem type, excluded type, source substring, required options,
  and any-of options.
- Prints one row per line in `source on target type fstype (options)` form.
- Skips blank lines and comment lines that start with `#`.

## Usage

    cargo run -- --type ext4,xfs --option rw

    /dev/sda2 on /home type ext4 (rw,relatime)

    cargo run -- --file fixtures/mounts --exclude-type tmpfs --any-option noatime,ro

Comma separated lists are accepted for every filter flag, and `--option` and
`--any-option` may be repeated. `--help` prints the full flag list.

## Exit codes

- `0` at least one row was printed
- `1` the table could not be read
- `2` the command line was invalid
- `3` the table parsed but nothing matched

## Caveats

- Malformed lines are reported on stderr and skipped; the rest still prints.
- Option matching is exact, so `ro` does not match `rootcontext=`.
- The parser reads text only; it does not query the live kernel or resolve
  symlinks.

## Tests

    cargo test

Unit tests live beside the parser and filter code they cover.
