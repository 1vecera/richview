//! Presets (STY-73). The five main presets are the builtin styles; the extended presets are
//! ordinary style files in the author syntax, each a main preset with colours and steps, so they
//! pass the same checks any author's file passes. Menus show the main five; the extended ones
//! appear under "More presets" (STY-05).

pub use richview_chart_spec::theme::{EXTENDED_PRESETS, preset_names};

/// The style file an extended preset stands for.
pub fn recipe(name: &str) -> Option<&'static str> {
    Some(match name {
        "midnight" => include_str!("../../assets/presets/midnight.rstyle.yaml"),
        "ledger" => include_str!("../../assets/presets/ledger.rstyle.yaml"),
        "meadow" => include_str!("../../assets/presets/meadow.rstyle.yaml"),
        "signal" => include_str!("../../assets/presets/signal.rstyle.yaml"),
        "chalk" => include_str!("../../assets/presets/chalk.rstyle.yaml"),
        _ => return None,
    })
}

/// Whether `name` names a preset, main or extended.
pub fn is_preset(name: &str) -> bool {
    super::builtin_style_names().contains(&name) || recipe(name).is_some()
}
