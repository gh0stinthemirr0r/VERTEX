//! Puts the licences of what VERTEX is made of into the program, when they have
//! been collected with `scripts/parts.mjs`.

use flate2::Compression;
use flate2::write::GzEncoder;
use std::io::Write;
use std::path::PathBuf;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("cargo:rerun-if-env-changed=VERTEX_LICENCES");
    println!("cargo:rerun-if-changed=build.rs");
    let mut packed = GzEncoder::new(Vec::new(), Compression::best());
    if let Ok(path) = std::env::var("VERTEX_LICENCES") {
        println!("cargo:rerun-if-changed={path}");
        packed.write_all(&std::fs::read(&path)?)?;
    }
    std::fs::write(PathBuf::from(std::env::var("OUT_DIR")?).join("licences.gz"), packed.finish()?)?;
    Ok(())
}
