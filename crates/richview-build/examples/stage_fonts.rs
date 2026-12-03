//! Stage the chart faces and their original notices beside the browser module.
use std::{env, path::PathBuf};

#[path = "../src/font_staging.rs"]
mod font_staging;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let output = PathBuf::from(
        env::args_os()
            .nth(1)
            .ok_or("missing chart asset directory")?,
    );
    font_staging::stage_browser_fonts(&output)
}
