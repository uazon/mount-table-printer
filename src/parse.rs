//! Parser for /proc/mounts style tables.

/// One decoded row from a mount table.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MountEntry {
    pub source: String,
    pub target: String,
    pub fstype: String,
    pub options: Vec<String>,
    pub dump: u8,
    pub pass: u8,
}

impl MountEntry {
    /// True when the option list contains `name` exactly.
    pub fn has_option(&self, name: &str) -> bool {
        self.options.iter().any(|opt| opt == name)
    }
}

/// A line that could not be decoded, kept so the CLI can report it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LineError {
    pub line: usize,
    pub reason: String,
}

/// Expand the octal escapes that mount tables use for spaces and tabs.
pub fn unescape(field: &str) -> String {
    let raw = field.as_bytes();
    let mut out: Vec<u8> = Vec::with_capacity(raw.len());
    let mut i = 0;
    while i < raw.len() {
        if raw[i] == b'\\' && i + 3 < raw.len() {
            let (a, b, c) = (raw[i + 1], raw[i + 2], raw[i + 3]);
            let octal = |x: u8| (b'0'..=b'7').contains(&x);
            if octal(a) && octal(b) && octal(c) {
                out.push((a - b'0') * 64 + (b - b'0') * 8 + (c - b'0'));
                i += 4;
                continue;
            }
        }
        out.push(raw[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// Decode a single non-empty line into a mount entry.
pub fn parse_line(line: &str) -> Result<MountEntry, String> {
    let fields: Vec<&str> = line.split_whitespace().collect();
    if fields.len() < 4 || fields.len() > 6 {
        return Err(format!("expected 4 to 6 fields, found {}", fields.len()));
    }
    let dump = match fields.get(4) {
        Some(value) => value
            .parse::<u8>()
            .map_err(|_| format!("bad dump field {value}"))?,
        None => 0,
    };
    let pass = match fields.get(5) {
        Some(value) => value
            .parse::<u8>()
            .map_err(|_| format!("bad pass field {value}"))?,
        None => 0,
    };
    let options = fields[3]
        .split(',')
        .filter(|opt| !opt.is_empty())
        .map(|opt| opt.to_string())
        .collect();
    Ok(MountEntry {
        source: unescape(fields[0]),
        target: unescape(fields[1]),
        fstype: fields[2].to_string(),
        options,
        dump,
        pass,
    })
}

/// Parse a whole table, collecting per-line errors instead of failing fast.
pub fn parse_table(text: &str) -> (Vec<MountEntry>, Vec<LineError>) {
    let mut entries = Vec::new();
    let mut errors = Vec::new();
    for (index, raw) in text.lines().enumerate() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        match parse_line(line) {
            Ok(entry) => entries.push(entry),
            Err(reason) => errors.push(LineError {
                line: index + 1,
                reason,
            }),
        }
    }
    (entries, errors)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unescape_spaces_and_tabs() {
        assert_eq!(unescape("/media/My\\040Disk"), "/media/My Disk");
        assert_eq!(unescape("a\\011b"), "a\tb");
    }

    #[test]
    fn unescape_leaves_plain_text_alone() {
        assert_eq!(unescape("/var/lib/docker"), "/var/lib/docker");
    }

    #[test]
    fn parse_line_splits_options() {
        let entry = parse_line("/dev/sda1 /boot ext4 rw,relatime 0 2").unwrap();
        assert_eq!(entry.fstype, "ext4");
        assert_eq!(entry.options, ["rw", "relatime"]);
        assert!(entry.has_option("rw"));
        assert!(!entry.has_option("ro"));
    }

    #[test]
    fn parse_line_rejects_short_rows() {
        assert!(parse_line("/dev/sda1 /boot ext4").is_err());
    }

    #[test]
    fn parse_table_skips_comments_and_reports_bad_rows() {
        let text = "# device target type options\n/dev/sda1 / ext4 rw 0 1\nbroken row\n";
        let (entries, errors) = parse_table(text);
        assert_eq!(entries.len(), 1);
        assert_eq!(errors.len(), 1);
        assert_eq!(errors[0].line, 3);
    }
}
