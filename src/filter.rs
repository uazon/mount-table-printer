//! Filtering rules applied to parsed mount rows.

use crate::parse::MountEntry;

/// Set of conditions a row must satisfy to be printed.
#[derive(Debug, Default, Clone)]
pub struct Filter {
    pub types: Vec<String>,
    pub exclude_types: Vec<String>,
    pub all_options: Vec<String>,
    pub any_options: Vec<String>,
    pub source_contains: Option<String>,
}

impl Filter {
    pub fn is_empty(&self) -> bool {
        self.types.is_empty()
            && self.exclude_types.is_empty()
            && self.all_options.is_empty()
            && self.any_options.is_empty()
            && self.source_contains.is_none()
    }

    pub fn matches(&self, entry: &MountEntry) -> bool {
        if !self.types.is_empty() && !self.types.iter().any(|kind| kind == &entry.fstype) {
            return false;
        }
        if self.exclude_types.iter().any(|kind| kind == &entry.fstype) {
            return false;
        }
        if let Some(needle) = &self.source_contains {
            if !entry.source.contains(needle.as_str()) {
                return false;
            }
        }
        if !self.all_options.iter().all(|opt| entry.has_option(opt)) {
            return false;
        }
        if !self.any_options.is_empty()
            && !self.any_options.iter().any(|opt| entry.has_option(opt))
        {
            return false;
        }
        true
    }
}

/// Split a comma separated flag value, dropping blanks and padding.
pub fn split_list(value: &str) -> Vec<String> {
    value
        .split(',')
        .map(str::trim)
        .filter(|part| !part.is_empty())
        .map(str::to_string)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parse::parse_line;

    fn sample() -> MountEntry {
        parse_line("/dev/sda2 /home ext4 rw,relatime 0 2").unwrap()
    }

    #[test]
    fn empty_filter_keeps_everything() {
        assert!(Filter::default().is_empty());
        assert!(Filter::default().matches(&sample()));
    }

    #[test]
    fn type_list_matches_exact_kinds() {
        let filter = Filter {
            types: split_list("xfs, ext4"),
            ..Filter::default()
        };
        assert!(filter.matches(&sample()));
        let other = Filter {
            types: split_list("ext"),
            ..Filter::default()
        };
        assert!(!other.matches(&sample()));
    }

    #[test]
    fn excluded_type_wins_over_allowed_type() {
        let filter = Filter {
            types: split_list("ext4"),
            exclude_types: split_list("ext4"),
            ..Filter::default()
        };
        assert!(!filter.matches(&sample()));
    }

    #[test]
    fn option_lists_require_all_or_any() {
        let all = Filter {
            all_options: split_list("rw,relatime"),
            ..Filter::default()
        };
        assert!(all.matches(&sample()));
        let missing = Filter {
            all_options: split_list("rw,noatime"),
            ..Filter::default()
        };
        assert!(!missing.matches(&sample()));
        let any = Filter {
            any_options: split_list("noatime,ro"),
            ..Filter::default()
        };
        assert!(!any.matches(&sample()));
    }

    #[test]
    fn source_substring_is_case_sensitive() {
        let filter = Filter {
            source_contains: Some("/dev/sd".into()),
            ..Filter::default()
        };
        assert!(filter.matches(&sample()));
    }
}
