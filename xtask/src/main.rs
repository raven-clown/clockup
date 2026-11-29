use std::fs;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode, Stdio};

mod errors;

const USAGE: &str = "usage: cargo run -p xtask -- errors [--check]";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let result = match args.as_slice() {
        ["errors"] => run_errors(false),
        ["errors", "--check"] => run_errors(true),
        _ => Err(USAGE.to_string()),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}

fn root() -> PathBuf {
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR"));
    manifest
        .parent()
        .map_or_else(|| manifest.join(".."), Path::to_path_buf)
}

fn run_errors(check: bool) -> Result<(), String> {
    let root = root();
    let catalog_path = root.join("errors").join("catalog.toml");
    let rust_path = root
        .join("crates")
        .join("errors")
        .join("src")
        .join("catalog.rs");
    let docs_path = root.join("docs").join("errors.md");
    let rust_name = "crates/errors/src/catalog.rs";
    let docs_name = "docs/errors.md";

    let source = read(&catalog_path)?;
    let catalog = errors::parse(&source).map_err(|problems| {
        format!(
            "errors/catalog.toml has problems:\n  {}",
            problems.join("\n  ")
        )
    })?;

    let rust = rustfmt(&errors::render_rust(&catalog))?;
    let docs = errors::render_docs(&catalog, &read(&docs_path)?)?;

    let mut stale = Vec::new();
    for (path, name, wanted) in [(&rust_path, rust_name, rust), (&docs_path, docs_name, docs)] {
        let current = fs::read_to_string(path).map(|s| s.replace("\r\n", "\n"));
        if current.as_deref().ok() == Some(wanted.as_str()) {
            continue;
        }
        if check {
            stale.push(name);
        } else {
            fs::write(path, wanted).map_err(|e| format!("cannot write {name}: {e}"))?;
            println!("wrote {name}");
        }
    }

    if !stale.is_empty() {
        return Err(format!(
            "out of date with errors/catalog.toml: {}\nrun: cargo run -p xtask -- errors",
            stale.join(", ")
        ));
    }
    println!(
        "{} error codes, generated files up to date",
        catalog.errors.len()
    );
    Ok(())
}

fn read(path: &Path) -> Result<String, String> {
    fs::read_to_string(path)
        .map(|s| s.replace("\r\n", "\n"))
        .map_err(|e| format!("cannot read {}: {e}", path.display()))
}

fn rustfmt(source: &str) -> Result<String, String> {
    let mut child = Command::new("rustfmt")
        .args(["--edition", "2024"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("cannot run rustfmt: {e}"))?;
    if let Some(mut stdin) = child.stdin.take() {
        stdin
            .write_all(source.as_bytes())
            .map_err(|e| format!("cannot write to rustfmt: {e}"))?;
    }
    let output = child
        .wait_with_output()
        .map_err(|e| format!("rustfmt failed: {e}"))?;
    if !output.status.success() {
        return Err(format!(
            "rustfmt rejected the generated code:\n{}",
            String::from_utf8_lossy(&output.stderr)
        ));
    }
    String::from_utf8(output.stdout)
        .map(|s| s.replace("\r\n", "\n"))
        .map_err(|e| format!("rustfmt output is not UTF-8: {e}"))
}
