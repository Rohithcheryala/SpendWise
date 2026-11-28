use std::error::Error;

use regex::Regex;

pub(crate) fn find_ignore_ascii_case(haystack: &str, needle: &str) -> Option<usize> {
    haystack
        .as_bytes()
        .windows(needle.len())
        .position(|w| w.eq_ignore_ascii_case(needle.as_bytes()))
}

pub(crate) fn contains_ignore_ascii_case(haystack: &str, needle: &str) -> bool {
    haystack
        .as_bytes()
        .windows(needle.len())
        .any(|w| w.eq_ignore_ascii_case(needle.as_bytes()))
}

pub fn timei64(input: &str) -> Result<i64, Box<dyn Error>> {
    let timestamp: i64 = jiff::civil::DateTime::strptime("%Y-%m-%d %H:%M:%S", input)?
        .to_zoned(jiff::tz::TimeZone::UTC)?
        .timestamp()
        .as_second();
    Ok(timestamp)
}

enum Condition {
    All(&'static [&'static str]),
    Any(&'static [&'static str]),
}

struct Rule {
    condition: Condition,
    pattern: &'static Regex,
    group: usize,
}

impl Rule {
    fn extract<'a>(&self, message: &'a str) -> Option<&'a str> {
        if !self.condition.matches(message) {
            return None;
        }

        self.pattern
            .captures(message)?
            .get(self.group)
            .map(|m| m.as_str().trim())
            .filter(|s| !s.is_empty())
    }
}

impl Condition {
    fn matches(&self, message: &str) -> bool {
        match self {
            Self::All(words) => words.iter().all(|s| contains_ignore_ascii_case(message, s)),
            Self::Any(words) => words.iter().any(|s| contains_ignore_ascii_case(message, s)),
        }
    }
}
pub(crate) trait StringExt {
    fn find_ignore_ascii_case(&self, needle: &str) -> Option<usize>;
    fn contains_ignore_case(&self, needle: &str) -> bool;
    fn contains_all_ignore_case(&self, needles: &[&str]) -> bool;
    fn contains_any_ignore_case(&self, needles: &[&str]) -> bool;
    fn starts_with_ignore_case(&self, prefix: &str) -> bool;
    fn ends_with_ignore_case(&self, suffix: &str) -> bool;
}

impl StringExt for str {
    fn find_ignore_ascii_case(&self, needle: &str) -> Option<usize> {
        self.as_bytes()
            .windows(needle.len())
            .position(|w| w.eq_ignore_ascii_case(needle.as_bytes()))
    }

    fn contains_ignore_case(&self, needle: &str) -> bool {
        self.as_bytes()
            .windows(needle.len())
            .any(|w| w.eq_ignore_ascii_case(needle.as_bytes()))
    }

    fn contains_all_ignore_case(&self, needles: &[&str]) -> bool {
        needles.iter().all(|needle| {
            self.as_bytes()
                .windows(needle.len())
                .any(|w| w.eq_ignore_ascii_case(needle.as_bytes()))
        })
    }

    fn contains_any_ignore_case(&self, needles: &[&str]) -> bool {
        needles.iter().any(|needle| {
            self.as_bytes()
                .windows(needle.len())
                .any(|w| w.eq_ignore_ascii_case(needle.as_bytes()))
        })
    }

    fn starts_with_ignore_case(&self, prefix: &str) -> bool {
        self.get(..prefix.len())
            .is_some_and(|s| s.eq_ignore_ascii_case(prefix))
    }

    fn ends_with_ignore_case(&self, suffix: &str) -> bool {
        self.get(self.len().saturating_sub(suffix.len())..)
            .is_some_and(|s| s.eq_ignore_ascii_case(suffix))
    }
}
