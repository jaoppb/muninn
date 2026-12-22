//! Generates the table of web app files the binary embeds: everything under `web/dist` with the
//! feature `web`, nothing without it.

use std::env;
use std::error::Error;
use std::fs;
use std::io::{self, Write as _};
use std::path::{Path, PathBuf};

const DIST: &str = "../../web/dist";

fn main() -> Result<(), Box<dyn Error>> {
    let entries = if env::var_os("CARGO_FEATURE_WEB").is_some() {
        embedded(&Path::new(&env::var("CARGO_MANIFEST_DIR")?).join(DIST))?
    } else {
        String::new()
    };
    let table = format!("const FILES: &[Asset] = &[\n{entries}];\n");
    fs::write(Path::new(&env::var("OUT_DIR")?).join("web_files.rs"), table)?;
    writeln!(io::stdout(), "cargo::rerun-if-changed=build.rs")?;
    Ok(())
}

/// One table entry per built file, in a stable order.
fn embedded(dist: &Path) -> Result<String, Box<dyn Error>> {
    writeln!(io::stdout(), "cargo::rerun-if-changed={}", dist.display())?;
    if !fs::metadata(dist.join("index.html")).is_ok_and(|page| page.is_file()) {
        let missing = "the feature `web` needs the built app: run `just web-build` first";
        return Err(format!("{}: {missing}", dist.display()).into());
    }
    let mut files = Vec::new();
    collect(dist, &mut files)?;
    files.sort();
    files.iter().map(|file| entry(dist, file)).collect()
}

fn collect(directory: &Path, files: &mut Vec<PathBuf>) -> io::Result<()> {
    for found in fs::read_dir(directory)? {
        add(found?.path(), files)?;
    }
    Ok(())
}

fn add(path: PathBuf, files: &mut Vec<PathBuf>) -> io::Result<()> {
    if fs::metadata(&path)?.is_dir() {
        return collect(&path, files);
    }
    files.push(path);
    Ok(())
}

fn entry(dist: &Path, file: &Path) -> Result<String, Box<dyn Error>> {
    let url = file
        .strip_prefix(dist)?
        .to_str()
        .ok_or("a file name is not UTF-8")?;
    let url = format!("/{url}");
    let source = fs::canonicalize(file)?;
    let source = source.to_str().ok_or("a path is not UTF-8")?;
    Ok(format!(
        "    Asset::new({url:?}, include_bytes!({source:?})),\n"
    ))
}
