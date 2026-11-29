use std::io::{self, Write};

use serde::Serialize;

#[derive(Debug, Serialize, PartialEq, Eq)]
pub struct Info {
    pub version: &'static str,
    pub os: &'static str,
    pub arch: &'static str,
}

pub fn info() -> Info {
    Info {
        version: env!("CARGO_PKG_VERSION"),
        os: std::env::consts::OS,
        arch: std::env::consts::ARCH,
    }
}

pub fn run(json: bool, out: &mut impl Write) -> io::Result<()> {
    let info = info();
    if json {
        serde_json::to_writer(&mut *out, &info)?;
        writeln!(out)
    } else {
        writeln!(out, "clockup {}   {} {}", info.version, info.os, info.arch)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_has_name_version_and_platform() {
        let mut out = Vec::new();
        run(false, &mut out).unwrap();
        let text = String::from_utf8(out).unwrap();
        assert_eq!(
            text,
            format!(
                "clockup {}   {} {}\n",
                env!("CARGO_PKG_VERSION"),
                std::env::consts::OS,
                std::env::consts::ARCH
            )
        );
    }

    #[test]
    fn json_has_the_same_fields() {
        let mut out = Vec::new();
        run(true, &mut out).unwrap();
        let value: serde_json::Value = serde_json::from_slice(&out).unwrap();
        assert_eq!(value["version"], env!("CARGO_PKG_VERSION"));
        assert_eq!(value["os"], std::env::consts::OS);
        assert_eq!(value["arch"], std::env::consts::ARCH);
    }
}
