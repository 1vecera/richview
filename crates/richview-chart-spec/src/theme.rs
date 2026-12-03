//! Resolve a package theme using the chart section of a report style.
use crate::figure::FigureStyle;
use crate::{Diagnostic, brand, css, settings};
use richview_chart::layout::ChartTheme;
use serde_json::{Value, json};
use std::sync::OnceLock;

pub const BASE_PRESETS: [&str; 5] = ["sleek", "air", "scientific", "brutalist", "hand-drawn"];
pub const EXTENDED_PRESETS: [&str; 5] = ["midnight", "ledger", "meadow", "signal", "chalk"];
pub const SETTINGS: [&str; 6] = [
    "text-size",
    "corners",
    "lines",
    "gridlines",
    "tint",
    "motion",
];
pub use settings::STEPS;

/// Every preset name, in the same order as the report style menu.
pub fn preset_names() -> Vec<&'static str> {
    BASE_PRESETS.into_iter().chain(EXTENDED_PRESETS).collect()
}

/// How the host sizes text drawn inside the plot.
pub enum PlotTextSize {
    /// Keep the engine's default size for existing reports.
    EngineDefault,
    /// Follow the style's five-step text-size setting.
    StyleSetting,
}

/// Read chart tokens, comparing report and package themes through the same mapping.
pub fn from_parts(
    chart: &Value,
    document: &Value,
    plot_text_size: PlotTextSize,
    token: impl Fn(&str) -> Option<String>,
) -> ChartTheme {
    let base = ChartTheme::default();
    let colors = |value: Option<&Value>| -> Option<Vec<String>> {
        match value {
            Some(Value::Array(items)) => Some(
                items
                    .iter()
                    .filter_map(Value::as_str)
                    .map(str::to_owned)
                    .collect(),
            ),
            Some(Value::String(name)) => Some(
                richview_chart::rmd_render::palette(name)
                    .iter()
                    .map(|c| (*c).to_owned())
                    .collect(),
            ),
            _ => None,
        }
    };
    let palette = colors(chart.get("palette"))
        .filter(|p| !p.is_empty())
        .unwrap_or(base.palette);
    let three = |key: &str| {
        chart
            .get(key)
            .and_then(Value::as_array)
            .map(|a| {
                a.iter()
                    .filter_map(Value::as_str)
                    .map(str::to_owned)
                    .collect::<Vec<_>>()
            })
            .filter(|r| r.len() == 3)
    };
    let text = |key: &str| chart.get(key).and_then(Value::as_str).map(str::to_owned);
    let surface = token("bg-chart")
        .or_else(|| token("bg"))
        .unwrap_or(base.surface);
    let curve = match chart.pointer("/line/smoothing").and_then(Value::as_str) {
        Some("straight") => "linear".to_owned(),
        Some("monotone") => "monotone".to_owned(),
        _ => text("curve").unwrap_or(base.curve),
    };
    ChartTheme {
        page: token("bg").unwrap_or_else(|| surface.clone()),
        surface,
        ink: token("chart-ink")
            .or_else(|| token("ink"))
            .unwrap_or(base.ink),
        ink_soft: token("ink-soft").unwrap_or(base.ink_soft),
        ink_faint: token("ink-faint").unwrap_or(base.ink_faint),
        rule: token("rule").unwrap_or(base.rule),
        // `gridlines` gives the chart's soft rules their own colour (STY-73).
        rule_soft: token("grid")
            .or_else(|| token("rule-soft"))
            .unwrap_or(base.rule_soft),
        accent: token("accent").unwrap_or(base.accent),
        palette,
        ramp: three("ramp").unwrap_or(base.ramp),
        negative_ramp: three("negative-ramp").unwrap_or_default(),
        data_font: text("font-family")
            .or_else(|| token("font-mono"))
            .unwrap_or(base.data_font),
        figures_font: text("font-numeric"),
        ui_font: token("font-ui").unwrap_or(base.ui_font),
        size: match plot_text_size {
            PlotTextSize::EngineDefault => base.size,
            PlotTextSize::StyleSetting => {
                base.size * settings::TEXT[settings::step(document, "text-size")]
            }
        },
        bar_radius: chart
            .get("bar-radius")
            .and_then(Value::as_f64)
            .unwrap_or(base.bar_radius),
        decals: chart
            .get("decals")
            .and_then(Value::as_bool)
            .unwrap_or(base.decals),
        flat_glow: chart.get("glow").and_then(Value::as_str) == Some("flat"),
        sign_hatch: chart.get("sign-cue").and_then(Value::as_str) == Some("hatch"),
        curve,
        curvature: chart
            .get("curvature")
            .and_then(Value::as_f64)
            .unwrap_or(base.curvature),
        motion: document
            .pointer("/motion/enabled")
            .and_then(Value::as_bool)
            .unwrap_or(true),
        motion_profile: motion_profile(document),
        legend: text("legend").unwrap_or(base.legend),
        down: token("down").unwrap_or(base.down),
        wide_bars: false,
        few_gridlines: false,
        stage_values: false,
    }
}

fn number(value: &Value) -> Option<f64> {
    value
        .as_f64()
        .or_else(|| value.as_str().and_then(|text| text.parse().ok()))
}

fn motion_profile(document: &Value) -> richview_chart::motion::Profile {
    let motion = &document["motion"];
    let defaults = richview_chart::motion::Profile::default();
    richview_chart::motion::Profile {
        character: motion["character"]
            .as_str()
            .map_or(defaults.character, str::to_owned),
        duration_ms: number(&motion["duration"]).unwrap_or(defaults.duration_ms),
        easing: richview_chart::motion::easing(motion["easing"].as_str().unwrap_or("standard")),
        stagger_ms: number(&motion["stagger"]).unwrap_or(defaults.stagger_ms),
    }
}

/// A theme and its paper counterpart, with any findings about the author's settings.
pub struct Themes {
    pub screen: ChartTheme,
    pub print: Option<ChartTheme>,
    pub diagnostics: Vec<Diagnostic>,
    pub(crate) figure: FigureStyle,
    pub(crate) preset: String,
}

#[derive(serde::Deserialize)]
struct Preset {
    screen: Value,
    #[serde(default)]
    print: Option<Value>,
}

fn presets() -> Option<&'static std::collections::BTreeMap<String, Preset>> {
    static PRESETS: OnceLock<Option<std::collections::BTreeMap<String, Preset>>> = OnceLock::new();
    PRESETS
        .get_or_init(|| serde_json::from_str(include_str!("presets.json")).ok())
        .as_ref()
}

pub(crate) fn preset_tokens(name: &str) -> &'static Value {
    presets()
        .and_then(|presets| presets.get(name))
        .map_or(&Value::Null, |preset| &preset.screen["tokens"])
}

fn issue(path: &str, message: impl Into<String>) -> Diagnostic {
    Diagnostic::new("error", "block.schema", message, path).with_location(None, "chart")
}

fn opaque_colour(value: &str) -> bool {
    let lower = value.to_ascii_lowercase();
    value.len() <= 80
        && !value.contains('/')
        && !lower.starts_with("rgba(")
        && !lower.starts_with("hsla(")
        && value.matches(',').count() <= 2
        && !value
            .strip_prefix('#')
            .is_some_and(|hex| matches!(hex.len(), 4 | 8))
        && richview_chart::color::parse(value).is_some()
}

fn package_settings(value: &Value, diagnostics: &mut Vec<Diagnostic>) -> (String, Value) {
    let fallback = if value.get("colors").is_some() {
        "air"
    } else {
        "sleek"
    };
    let mut preset = fallback.to_owned();
    let mut options = json!({});
    if value.is_null() {
        return (preset, options);
    }
    let mapping = if let Some(name) = value.as_str() {
        json!({"preset": name})
    } else {
        value.clone()
    };
    let Some(map) = mapping.as_object() else {
        diagnostics.push(issue(
            "chart.theme",
            "chart.theme: expected a preset name or theme mapping",
        ));
        return (preset, options);
    };
    for (key, value) in map {
        let path = format!("chart.theme.{key}");
        match key.as_str() {
            "preset" => match value.as_str().filter(|name| preset_names().contains(name)) {
                Some(name) => preset = name.to_owned(),
                None => diagnostics.push(issue(
                    &path,
                    format!("{path}: expected one of {}", preset_names().join(", ")),
                )),
            },
            "colors" => {
                let Some(colors) = value.as_object() else {
                    diagnostics.push(issue(&path, format!("{path}: expected a colour mapping")));
                    continue;
                };
                for (key, color) in colors {
                    let path = format!("{path}.{key}");
                    if !matches!(key.as_str(), "brand" | "secondary" | "background") {
                        diagnostics.push(issue(
                            &path,
                            format!("{path}: expected brand, secondary or background"),
                        ));
                    } else if color.as_str().is_some_and(opaque_colour) {
                        options["colors"][key] = color.clone();
                    } else {
                        diagnostics
                            .push(issue(&path, format!("{path}: expected an opaque colour")));
                    }
                }
            }
            key if SETTINGS.contains(&key) => {
                if let Some(index) = value.as_str().and_then(settings::step_index) {
                    options["steps"][key] = json!(index);
                } else {
                    diagnostics.push(issue(
                        &path,
                        format!("{path}: expected one of {}", STEPS.join(", ")),
                    ));
                }
            }
            _ => diagnostics.push(issue(&path, format!("{path}: unknown theme setting"))),
        }
    }
    (preset, options)
}

fn merge(into: &mut Value, from: &Value) {
    if let (Value::Object(into), Value::Object(from)) = (&mut *into, from) {
        for (key, value) in from {
            merge(into.entry(key).or_insert(Value::Null), value);
        }
    } else {
        *into = from.clone();
    }
}

fn resolve(
    document: Value,
    overrides: &Value,
    paper: bool,
    diagnostics: &mut Vec<Diagnostic>,
) -> (ChartTheme, FigureStyle) {
    let document = resolve_document(document, overrides, paper, diagnostics);
    let theme = from_parts(
        &document["chart"],
        &document,
        PlotTextSize::StyleSetting,
        |name| document["tokens"].get(name).map(token_value),
    );
    (theme, FigureStyle::from_tokens(&document["tokens"]))
}

fn token_value(token: &Value) -> String {
    match token {
        Value::String(text) => text.clone(),
        other => other.to_string(),
    }
}

fn resolve_document(
    mut document: Value,
    overrides: &Value,
    paper: bool,
    diagnostics: &mut Vec<Diagnostic>,
) -> Value {
    if !overrides.is_null() {
        merge(&mut document["settings"], overrides);
    }
    if paper
        && document
            .pointer("/settings/colors/background")
            .and_then(Value::as_str)
            .and_then(richview_chart::color::parse)
            .is_some_and(brand::is_dark)
        && let Some(colors) = document["settings"]["colors"].as_object_mut()
    {
        colors.remove("background");
    }
    settings::apply(&mut document);
    derive_author_colours(&mut document, None, Some("chart.theme.colors"), diagnostics);
    if document["motion"]["character"] == "still" {
        document["motion"]["enabled"] = json!(false);
    }
    document
}

pub(crate) const PACKAGE_STYLE: &str = "_rvPackageStyle";

/// Scope the canonical preset's DOM rules and tokens to one mounted chart.
#[doc(hidden)]
pub fn chart_dom_css(block: &Value) -> String {
    use std::{collections::BTreeMap, fmt::Write};
    let theme = block
        .get(PACKAGE_STYLE)
        .unwrap_or(&block[crate::fonts::PRESET]);
    let (name, overrides) = package_settings(theme, &mut Vec::new());
    let Some(preset) = presets().and_then(|presets| presets.get(&name)) else {
        return String::new();
    };
    let document = resolve_document(preset.screen.clone(), &overrides, false, &mut Vec::new());
    let mut props = BTreeMap::new();
    if let Some(tokens) = document["tokens"].as_object() {
        for (name, value) in tokens {
            let value = token_value(value);
            if !css::sink_refuses(&value) {
                props.insert(format!("--rv-{name}"), value);
            }
        }
    }
    let components = &document["components"];
    let mut out = String::new();
    for (name, selector) in [
        (
            "heading",
            ".rv-chart .rv-chart__title,.rv-chart-dialog__title",
        ),
        ("table-head", ".rv-chart__table th,.rv-chart-dialog th"),
    ] {
        let component = &components[name];
        for (key, property) in css::TEXT_PROPERTIES {
            if let Some(rule) = component
                .get(key)
                .and_then(|value| css::text_rule(value, selector, property))
            {
                out.push_str(&rule);
            }
        }
        if let Some(font) = component["font"].as_str() {
            out.push_str(&css::font_rule(font, selector));
        }
    }
    out.push_str(&css::figure_css(components));
    if components.pointer("/rules/style").and_then(Value::as_str) == Some("pencil")
        && let Some(ink) = props.get("--rv-ink")
    {
        out.push_str(&css::pencil_table_css(
            &[".rv-chart__table", ".rv-chart-dialog"],
            ink,
        ));
    }
    out.push_str(&css::figure_padding_css(&document));
    out.push_str(&css::figure_outline_css(&document));
    out.push_str(":scope{");
    out.push_str(css::RHYTHM);
    out.push_str(css::BODY_TEXT);
    if let Some(edge) = css::readout_edge(&props) {
        let _ = write!(out, "--rv-readout-rule:var({edge});");
    }
    for (name, value) in &props {
        if !name.ends_with(settings::PHONE_SUFFIX) {
            let _ = write!(out, "{name}:{value};");
        }
    }
    let _ = write!(
        out,
        "}}@media(max-width:{}px){{:scope{{",
        settings::PHONE_TEXT_MAX_WIDTH
    );
    for (name, value) in &props {
        if let Some(name) = name.strip_suffix(settings::PHONE_SUFFIX) {
            let _ = write!(out, "{name}:{value};");
        }
    }
    out.push_str("}}");
    out
}

/// Resolve a preset or a preset with the author's colours and whole-chart settings.
pub fn theme(value: &Value) -> Themes {
    let mut diagnostics = Vec::new();
    let (name, overrides) = package_settings(value, &mut diagnostics);
    let preset = presets().and_then(|presets| presets.get(&name));
    if preset.is_none() {
        diagnostics.push(
            Diagnostic::new(
                "error",
                "chart.failed",
                "The bundled chart preset could not be read",
                "chart.theme",
            )
            .with_location(None, "chart"),
        );
    }
    let (screen, figure) = resolve(
        preset.map_or_else(|| json!({}), |p| p.screen.clone()),
        &overrides,
        false,
        &mut diagnostics,
    );
    let dark_override = overrides
        .pointer("/colors/background")
        .and_then(Value::as_str)
        .and_then(richview_chart::color::parse)
        .is_some_and(brand::is_dark);
    let print = preset
        .and_then(|p| {
            p.print
                .as_ref()
                .or_else(|| dark_override.then_some(&p.screen))
        })
        .map(|base| {
            let (mut paper, _) = resolve(base.clone(), &overrides, true, &mut Vec::new());
            paper.data_font = screen.data_font.clone();
            paper.figures_font = screen.figures_font.clone();
            paper.ui_font = screen.ui_font.clone();
            paper
        })
        .filter(|theme| *theme != screen);
    Themes {
        screen,
        print,
        diagnostics,
        figure,
        preset: name,
    }
}

/// Text set on the accent, as in Brutalist's knockout metric (STY-33): white or black, whichever
/// stands out more. One of the two always reaches 4.5:1, so any accent that meets its own floor
/// can carry text (STY-73).
pub fn on_accent(merged: &mut Value) {
    use richview_chart::color;
    let Some(accent) = merged
        .pointer("/tokens/accent")
        .and_then(Value::as_str)
        .and_then(color::parse)
    else {
        return;
    };
    let white = color::Oklch::new(1.0, 0.0, 0.0);
    let black = color::Oklch::new(0.0, 0.0, 0.0);
    let text = if color::contrast(white, accent) >= color::contrast(black, accent) {
        "oklch(1 0 0)"
    } else {
        "oklch(0 0 0)"
    };
    merged["tokens"]["on-accent"] = json!(text);
}

/// Derive every colour from the author's colours and the colour steps (STY-73), then put back
/// the author's palette, when supplied.
pub fn derive_author_colours(
    merged: &mut Value,
    palette: Option<Value>,
    colours_at: Option<&str>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let colours = merged.pointer("/settings/colors").cloned();
    let text = |key: &str| {
        colours
            .as_ref()
            .and_then(|colours| colours.get(key))
            .and_then(Value::as_str)
            .map(str::to_owned)
    };
    let (brand, secondary, background) = (text("brand"), text("secondary"), text("background"));
    let tint = settings::step(merged, "tint");
    let gridlines = settings::step(merged, "gridlines");
    let Some(derived) = brand::derive_colours(
        merged,
        brand::Colours {
            brand: brand.as_deref(),
            secondary: secondary.as_deref(),
            background: background.as_deref(),
        },
        tint,
        gridlines,
    ) else {
        return;
    };
    let at = colours_at.unwrap_or("styles");
    if derived.adjusted {
        let accent = derived.layer["tokens"]["accent"].as_str().unwrap_or("");
        let link = derived.layer["tokens"]["link"].as_str().unwrap_or("");
        diagnostics.push(Diagnostic::new(
            "info",
            "style.company-adjusted",
            format!(
                "Brand colour {} was moved to accent {accent} and link {link} to meet contrast on the page",
                brand.as_deref().unwrap_or("")
            ),
            format!("{at}.brand"),
        ));
    }
    if derived.secondary_skipped {
        diagnostics.push(Diagnostic::new(
            "info",
            "style.company-secondary",
            format!(
                "The secondary colour {} was left out because it could not be told from the first series",
                secondary.as_deref().unwrap_or("")
            ),
            format!("{at}.secondary"),
        ));
    } else if let Some(adjusted) = &derived.secondary_adjusted {
        diagnostics.push(Diagnostic::new(
            "info",
            "style.company-secondary",
            format!(
                "The secondary colour {} was adjusted to {adjusted} for contrast and distinction",
                secondary.as_deref().unwrap_or("")
            ),
            format!("{at}.secondary"),
        ));
    }
    if let Some(page) = &derived.background_adjusted {
        diagnostics.push(Diagnostic::new(
            "info",
            "style.company-adjusted",
            format!(
                "Page colour {} was moved to {page}, only as far as text needs to reach 7:1 and four series 3:1 on it",
                background.as_deref().unwrap_or("")
            ),
            format!("{at}.background"),
        ));
    }
    if derived.palette_failed {
        diagnostics.push(Diagnostic::new(
            "warning",
            "style.company-palette",
            "A distinct six-colour palette could not be derived; the preset's palette remains",
            format!("{at}.brand"),
        ));
    }
    merge(merged, &derived.layer);
    if let Some(palette) = palette {
        merged["chart"]["palette"] = palette;
    }
    // Text set on the accent (Brutalist's knockout metric) takes white or black, whichever
    // stands out more, once the author's colours chose the accent.
    if colours.is_some() {
        on_accent(merged);
    }
}
