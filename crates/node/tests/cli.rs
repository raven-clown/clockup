use std::io;
use std::process::Command;

fn clockup(args: &[&str]) -> io::Result<(bool, String)> {
    let out = Command::new(env!("CARGO_BIN_EXE_clockup"))
        .args(args)
        .env("NO_COLOR", "1")
        .output()?;
    let text = String::from_utf8(out.stdout).map_err(io::Error::other)?;
    Ok((out.status.success(), text))
}

#[test]
fn version_prints_the_crate_version() {
    let (ok, text) = clockup(&["version"]).unwrap();
    assert!(ok);
    assert!(text.starts_with(&format!("clockup {}", env!("CARGO_PKG_VERSION"))));
}

#[test]
fn version_json_is_one_object() {
    let (ok, text) = clockup(&["version", "--json"]).unwrap();
    assert!(ok);
    assert!(text.starts_with('{') && text.trim_end().ends_with('}'));
    assert!(text.contains(&format!("\"version\":\"{}\"", env!("CARGO_PKG_VERSION"))));
}

#[test]
fn no_command_prints_help() {
    let (ok, text) = clockup(&[]).unwrap();
    assert!(ok);
    assert!(text.contains("Usage: clockup"));
    assert!(text.contains("version"));
}
