use std::fmt;

mod catalog;

pub use catalog::Code;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Severity {
    Fatal,
    Error,
    Warn,
    Info,
}

impl Severity {
    pub const fn as_str(self) -> &'static str {
        match self {
            Severity::Fatal => "fatal",
            Severity::Error => "error",
            Severity::Warn => "warn",
            Severity::Info => "info",
        }
    }
}

impl fmt::Display for Severity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Shown {
    Run,
    Check,
    Doctor,
    Api,
    Cli,
}

#[derive(Debug)]
pub struct Entry {
    pub code: &'static str,
    pub severity: Severity,
    pub message: &'static str,
    pub fix: &'static str,
    pub shown_in: &'static [Shown],
    pub retired: bool,
}

impl Code {
    pub fn entry(self) -> &'static Entry {
        &catalog::ENTRIES[self as usize]
    }

    pub fn as_str(self) -> &'static str {
        self.entry().code
    }

    pub fn severity(self) -> Severity {
        self.entry().severity
    }

    pub fn parse(s: &str) -> Option<Code> {
        Code::ALL.iter().copied().find(|c| c.as_str() == s)
    }
}

impl fmt::Display for Code {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Problem {
    code: Code,
    fields: Vec<(&'static str, String)>,
}

impl Problem {
    pub fn new(code: Code) -> Self {
        Self {
            code,
            fields: Vec::new(),
        }
    }

    pub fn with(mut self, key: &'static str, value: impl fmt::Display) -> Self {
        self.fields.push((key, value.to_string()));
        self
    }

    pub fn code(&self) -> Code {
        self.code
    }

    pub fn severity(&self) -> Severity {
        self.code.severity()
    }

    pub fn message(&self) -> String {
        fill(self.code.entry().message, &self.fields)
    }

    pub fn fix(&self) -> String {
        fill(self.code.entry().fix, &self.fields)
    }
}

impl fmt::Display for Problem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} [{}] {}\nfix: {}",
            self.code,
            self.severity(),
            self.message(),
            self.fix()
        )
    }
}

impl std::error::Error for Problem {}

// unknown placeholders stay as {name} so a missing field shows up in the output
fn fill(template: &str, fields: &[(&'static str, String)]) -> String {
    let mut out = String::with_capacity(template.len() + 16);
    let mut rest = template;
    while let Some(open) = rest.find('{') {
        out.push_str(&rest[..open]);
        let after = &rest[open + 1..];
        match after.find('}') {
            Some(close) => {
                let key = &after[..close];
                match fields.iter().find(|(k, _)| *k == key) {
                    Some((_, value)) => out.push_str(value),
                    None => {
                        out.push('{');
                        out.push_str(key);
                        out.push('}');
                    }
                }
                rest = &after[close + 1..];
            }
            None => {
                out.push_str(&rest[open..]);
                rest = "";
            }
        }
    }
    out.push_str(rest);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renders_code_severity_message_and_fix() {
        let p = Problem::new(Code::Net0001)
            .with("port", 64738)
            .with("name", "city")
            .with("free", "0.0.0.0:64750");
        assert_eq!(
            p.to_string(),
            "NET-0001 [fatal] port 64738 is already in use by another program\n\
             fix: stop that program, or pick another address with: clockup add city --listen 0.0.0.0:64750"
        );
    }

    #[test]
    fn missing_field_keeps_placeholder() {
        let p = Problem::new(Code::Net0001);
        assert!(p.message().contains("{port}"));
    }

    #[test]
    fn codes_are_unique_sorted_and_round_trip() {
        let mut prev = "";
        for code in Code::ALL {
            let s = code.as_str();
            assert!(s > prev, "{s} is out of order or repeated");
            assert_eq!(Code::parse(s), Some(*code));
            prev = s;
        }
        assert_eq!(Code::parse("NOPE-0001"), None);
    }

    #[test]
    fn entries_line_up_with_variants() {
        for code in Code::ALL {
            assert_eq!(code.entry().code, code.as_str());
            assert!(!code.entry().fix.is_empty(), "{code} has no fix");
        }
    }

    #[test]
    fn fill_handles_braces_without_close() {
        assert_eq!(fill("a {b", &[]), "a {b");
    }
}
