//! Embed the staged chart-only Wasm and its generated module in native HTML exports.
use std::{env, fs, path::PathBuf};

fn main() {
    let manifest = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap());
    let source = manifest.join("assets");
    let output = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    for name in ["richview_charts.js", "richview_charts_bg.wasm"] {
        let input = source.join(name);
        println!("cargo:rerun-if-changed={}", input.display());
        let bytes = match fs::read(input) {
            Ok(bytes) => bytes,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Vec::new(),
            Err(error) => panic!("read chart asset: {error}"),
        };
        fs::write(output.join(name), bytes).expect("stage native chart asset");
    }
}
