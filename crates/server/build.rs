//! Generates the table of web app files the binary embeds: everything under `web/dist` with the
//! feature `web`, nothing without it. The text files are compressed here, at the maximum level,
//! and a copy is embedded only when it is smaller than its file.

use std::env;
use std::error::Error;
use std::fs;
use std::io::{self, Write as _};
use std::path::{Path, PathBuf};

use brotli::BrotliCompress;
use brotli::enc::BrotliEncoderParams;
use flate2::Compression;
use flate2::write::GzEncoder;

const DIST: &str = "../../web/dist";
/// The other files, such as fonts and images, are compressed already.
const TEXT: [&str; 7] = ["css", "html", "js", "json", "svg", "txt", "webmanifest"];
const BROTLI_QUALITY: i32 = 11;

fn main() -> Result<(), Box<dyn Error>> {
    let out = PathBuf::from(env::var("OUT_DIR")?);
    let entries = if env::var_os("CARGO_FEATURE_WEB").is_some() {
        let dist = Path::new(&env::var("CARGO_MANIFEST_DIR")?).join(DIST);
        embedded(&dist, &out)?
    } else {
        String::new()
    };
    let table = format!("const FILES: &[Asset] = &[\n{entries}];\n");
    fs::write(out.join("web_files.rs"), table)?;
    writeln!(io::stdout(), "cargo::rerun-if-changed=build.rs")?;
    Ok(())
}

/// One table entry per built file, in a stable order.
fn embedded(dist: &Path, out: &Path) -> Result<String, Box<dyn Error>> {
    writeln!(io::stdout(), "cargo::rerun-if-changed={}", dist.display())?;
    if !fs::metadata(dist.join("index.html")).is_ok_and(|page| page.is_file()) {
        let missing = "the feature `web` needs the built app: run `just web-build` first";
        return Err(format!("{}: {missing}", dist.display()).into());
    }
    let mut files = Vec::new();
    collect(dist, &mut files)?;
    files.sort();
    let numbered = files.iter().enumerate();
    numbered
        .map(|(index, file)| {
            let copies = copies(file, &out.join(format!("web-{index}")))?;
            entry(dist, file, &copies)
        })
        .collect()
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

fn entry(dist: &Path, file: &Path, copies: &str) -> Result<String, Box<dyn Error>> {
    let url = file.strip_prefix(dist)?;
    let url = format!("/{}", utf8(url)?);
    let source = fs::canonicalize(file)?;
    let source = utf8(&source)?;
    Ok(format!(
        "    Asset::new({url:?}, include_bytes!({source:?})){copies},\n"
    ))
}

fn utf8(path: &Path) -> Result<&str, &'static str> {
    path.to_str().ok_or("a path is not UTF-8")
}

/// The calls that add the compressed copies of a text file, written beside `target`.
fn copies(file: &Path, target: &Path) -> Result<String, Box<dyn Error>> {
    let extension = file.extension().and_then(|extension| extension.to_str());
    if !extension.is_some_and(|extension| TEXT.contains(&extension)) {
        return Ok(String::new());
    }
    let bytes = fs::read(file)?;
    let size = bytes.len();
    let brotli = smaller("with_brotli", brotli(&bytes)?, size);
    let gzip = smaller("with_gzip", gzip(&bytes)?, size);
    Ok([
        written(brotli, &target.with_extension("br"))?,
        written(gzip, &target.with_extension("gz"))?,
    ]
    .concat())
}

/// A compressed copy and the builder method that adds it to its file.
struct Packed {
    method: &'static str,
    bytes: Vec<u8>,
}

fn smaller(method: &'static str, bytes: Vec<u8>, original: usize) -> Option<Packed> {
    (bytes.len() < original).then_some(Packed { method, bytes })
}

fn written(copy: Option<Packed>, target: &Path) -> Result<String, Box<dyn Error>> {
    let Some(copy) = copy else {
        return Ok(String::new());
    };
    fs::write(target, copy.bytes)?;
    let target = utf8(target)?;
    Ok(format!(".{}(include_bytes!({target:?}))", copy.method))
}

fn brotli(mut bytes: &[u8]) -> io::Result<Vec<u8>> {
    let params = BrotliEncoderParams {
        quality: BROTLI_QUALITY,
        ..BrotliEncoderParams::default()
    };
    let mut compressed = Vec::new();
    BrotliCompress(&mut bytes, &mut compressed, &params)?;
    Ok(compressed)
}

fn gzip(bytes: &[u8]) -> io::Result<Vec<u8>> {
    let mut encoder = GzEncoder::new(Vec::new(), Compression::best());
    encoder.write_all(bytes)?;
    encoder.finish()
}
