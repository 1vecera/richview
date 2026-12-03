//! Figure framing for the standalone chart hosts.

use crate::{figure_metrics::FaceMetrics, fonts, settings};
use richview_chart::{
    color,
    geometry::{Geometry, Legend, Swatch},
    payload::Payload,
    svg,
    text::Font,
    vector,
};
use serde_json::Value;
use std::fmt::Write;

const INSET: &str = "_rvPackageInset";

pub(crate) enum SvgOutput {
    Browser { embed_fonts: bool },
    Raster,
}

impl SvgOutput {
    fn colour(&self, value: &str, fallback: &str) -> String {
        color::parse(value).map_or_else(
            || fallback.to_owned(),
            |colour| match self {
                Self::Browser { .. } => colour.css(),
                Self::Raster => colour.hex(),
            },
        )
    }
}

struct FigureText {
    font: Font,
    regular: Option<&'static FaceMetrics>,
    family: String,
    size: f64,
    weight: u16,
    fill: String,
}

impl FigureText {
    fn new(family: &str, size: f64, weight: u16, fill: String) -> Self {
        Self {
            font: Font::new(family),
            regular: FaceMetrics::for_stack(family).filter(|_| weight == 400),
            family: escape(family),
            size,
            weight,
            fill,
        }
    }

    fn width(&self, value: &str) -> f64 {
        self.regular.map_or_else(
            || self.font.width(value, self.size),
            |metrics| metrics.width(value, self.size),
        )
    }

    fn wrap(&self, value: &str, width: f64) -> Vec<String> {
        // Fill each line in reading order as the HTML note and legend do.
        let mut lines = Vec::new();
        let mut line = String::new();
        for word in value.split_ascii_whitespace() {
            let candidate = if line.is_empty() {
                word.to_owned()
            } else {
                format!("{line} {word}")
            };
            if !line.is_empty() && self.width(&candidate) > width {
                lines.push(std::mem::replace(&mut line, word.to_owned()));
            } else {
                line = candidate;
            }
        }
        if !line.is_empty() {
            lines.push(line);
        }
        lines
    }

    fn draw(&self, out: &mut String, lines: &[String], x: f64, mut y: f64) -> f64 {
        let Self {
            font,
            family,
            size,
            weight,
            fill,
            ..
        } = self;
        for line in lines {
            let baseline = y + font.baseline_offset(*size);
            let line = escape(line);
            let _ = write!(
                out,
                "<text x=\"{x}\" y=\"{baseline:.2}\" font-family=\"{family}\" font-size=\"{size:.2}\" font-weight=\"{weight}\" fill=\"{fill}\">{line}</text>"
            );
            y += font.line_height(*size);
        }
        y
    }
}

// Match the legend's UI text, entry gap and swatches in the shared figure stylesheet.
const LEGEND_TEXT_SIZE: f64 = 12.0;
const LEGEND_ENTRY_GAP: f64 = 14.0;
const LEGEND_LABEL_GAP: f64 = 6.4;

struct LegendCue<'a> {
    attributes: &'a str,
    body: &'a str,
    width: f64,
    height: f64,
}

impl<'a> LegendCue<'a> {
    fn from_svg(markup: &'a str) -> Option<Self> {
        let (attributes, body) = markup.strip_prefix("<svg ")?.split_once('>')?;
        let attribute = |name| {
            attributes
                .split_once(name)?
                .1
                .split_once('"')?
                .0
                .parse()
                .ok()
        };
        Some(Self {
            attributes,
            body: body.strip_suffix("</svg>")?,
            width: attribute(" width=\"")?,
            height: attribute(" height=\"")?,
        })
    }

    fn draw(&self, out: &mut String, entry: usize, x: f64, y: f64) {
        let Self {
            attributes,
            body,
            width,
            height,
        } = self;
        let _ = write!(out, "<svg x=\"{x:.2}\" y=\"{y:.2}\" {attributes}>");
        if attributes.contains("border-radius:50%") {
            // The circular hatch is clipped in HTML by CSS. A vector clip also works in resvg.
            let (cx, cy) = (width / 2.0, height / 2.0);
            let _ = write!(
                out,
                "<defs><clipPath id=\"rv-legend-cue-{entry}\"><circle cx=\"{cx}\" cy=\"{cy}\" r=\"{cx}\"/></clipPath></defs><g clip-path=\"url(#rv-legend-cue-{entry})\">{body}</g>"
            );
        } else {
            out.push_str(body);
        }
        out.push_str("</svg>");
    }
}

fn draw_legend(
    out: &mut String,
    geometry: &Geometry,
    legend: &Legend,
    text: &FigureText,
    inset: f64,
    mut y: f64,
) -> f64 {
    let (shape, plain_width, plain_height) = match legend.swatch {
        Swatch::Square => ("square", 9.0, 9.0),
        Swatch::Line => ("line", 14.0, 2.0),
        Swatch::Dot => ("dot", 9.0, 9.0),
    };
    let mut x = inset;
    let mut row_height: f64 = 0.0;
    let limit = inset + geometry.width;
    out.push_str("<g data-rv-export=\"legend\">");
    for &entry in &legend.entries {
        let Some(series) = geometry.series.get(entry) else {
            continue;
        };
        let cue_svg = vector::legend_swatch(geometry, entry, legend.swatch);
        let cue = cue_svg.as_deref().and_then(LegendCue::from_svg);
        let (w, h) = cue
            .as_ref()
            .map_or((plain_width, plain_height), |cue| (cue.width, cue.height));
        let available = (geometry.width - w - LEGEND_LABEL_GAP).max(1.0);
        let lines = text.wrap(&series.name, available);
        let label_width = lines
            .iter()
            .map(|line| text.width(line))
            .fold(0.0, f64::max);
        let width = w + LEGEND_LABEL_GAP + label_width;
        if x > inset && x + width > limit {
            x = inset;
            y += row_height + 2.0;
            row_height = 0.0;
        }
        let text_height = text.font.line_height(text.size) * lines.len() as f64;
        let entry_height = text_height.max(h);
        let swatch_y = y + (entry_height - h) / 2.0;
        let _ = write!(out, "<g data-rv-swatch=\"{shape}\">");
        match cue {
            Some(cue) => cue.draw(out, entry, x, swatch_y),
            None if matches!(legend.swatch, Swatch::Dot) => {
                let r = h / 2.0;
                let _ = write!(
                    out,
                    "<circle cx=\"{:.2}\" cy=\"{:.2}\" r=\"{r}\" fill=\"{}\"/>",
                    x + r,
                    swatch_y + r,
                    series.color.hex()
                );
            }
            None => {
                let _ = write!(
                    out,
                    "<rect x=\"{x:.2}\" y=\"{swatch_y:.2}\" width=\"{w}\" height=\"{h}\" fill=\"{}\"/>",
                    series.color.hex()
                );
            }
        }
        text.draw(
            out,
            &lines,
            x + w + LEGEND_LABEL_GAP,
            y + (entry_height - text_height) / 2.0,
        );
        out.push_str("</g>");
        x += width + LEGEND_ENTRY_GAP;
        row_height = row_height.max(entry_height);
    }
    out.push_str("</g>");
    y + row_height
}

#[derive(Default)]
pub(crate) struct FigureStyle {
    pub(crate) inset: f64,
    title_sizes: [f64; 2],
    small_sizes: [f64; 2],
    title_font: String,
    subtitle_font: String,
}

impl FigureStyle {
    pub(crate) fn from_tokens(tokens: &Value) -> Self {
        let px = |name: &str| {
            tokens[name]
                .as_str()
                .and_then(|value| value.strip_suffix("px"))
                .and_then(|value| value.parse::<f64>().ok())
        };
        let sizes = |name| {
            let desktop = px(name).unwrap_or_default();
            let phone = px(&format!("{name}{}", settings::PHONE_SUFFIX)).unwrap_or(desktop);
            [desktop, phone]
        };
        let base = sizes("size-base");
        let line = &tokens["line-base"];
        let line = line.as_f64().or_else(|| line.as_str()?.parse().ok());
        let text = tokens["font-text"].as_str().unwrap_or("system-ui");
        Self {
            // The report uses half a body line for spacing around figure captions.
            inset: (base[0] * line.unwrap_or_default() / 2.0).round(),
            title_sizes: base.map(|size| size * 0.9),
            small_sizes: sizes("size-small"),
            title_font: tokens["font-display"].as_str().unwrap_or(text).to_owned(),
            subtitle_font: text.to_owned(),
        }
    }

    pub(crate) fn apply(&self, payload: &mut Payload) {
        payload.block[INSET] = Value::from(self.inset);
    }

    pub(crate) fn svg(&self, geometry: &Geometry, payload: &Payload, output: SvgOutput) -> String {
        let width = geometry.width + 2.0 * self.inset;
        // The export's width is its viewport. Use the same phone tokens the DOM
        // applies at this width, without letting raster scale affect line breaks.
        let phone = usize::from(width <= settings::PHONE_TEXT_MAX_WIDTH);
        let title_size = self.title_sizes[phone];
        let small_size = self.small_sizes[phone];
        let title = payload.block["title"].as_str().unwrap_or_default();
        let subtitle = payload.block["subtitle"].as_str().unwrap_or_default();
        let label = [title, subtitle, &geometry.summary]
            .into_iter()
            .filter(|text| !text.trim().is_empty())
            .collect::<Vec<_>>()
            .join(". ");
        let mut y = self.inset;
        let mut contents = String::new();
        for (text, size, family, weight, ink) in [
            (title, title_size, &self.title_font, 600, &payload.theme.ink),
            (
                subtitle,
                small_size,
                &self.subtitle_font,
                400,
                &payload.theme.ink_soft,
            ),
        ] {
            if text.trim().is_empty() {
                continue;
            }
            let fill = output.colour(ink, "currentColor");
            let style = FigureText::new(family, size, weight, fill);
            let lines = style.font.wrap(text, size, geometry.width, usize::MAX);
            y = style.draw(&mut contents, &lines, self.inset, y);
        }
        let inset = self.inset;
        let gap = inset / 2.0;
        let foot_ink = output.colour(&payload.theme.ink_soft, "currentColor");
        let legend_text = FigureText::new(
            &payload.theme.ui_font,
            LEGEND_TEXT_SIZE,
            400,
            foot_ink.clone(),
        );
        let legend = geometry
            .legend
            .as_ref()
            .filter(|legend| !legend.entries.is_empty());
        if let Some(legend) = legend.filter(|legend| !legend.bottom) {
            y = draw_legend(
                &mut contents,
                geometry,
                legend,
                &legend_text,
                inset,
                y + gap,
            ) + gap;
        }
        let plot = vector::svg(geometry, &payload.theme);
        let plot = plot.replacen(
            "<svg ",
            &format!("<svg x=\"{inset}\" y=\"{y:.2}\" overflow=\"visible\" aria-hidden=\"true\" "),
            1,
        );
        contents.push_str(&plot);
        y += geometry.height;
        if let Some(legend) = legend.filter(|legend| legend.bottom) {
            y = draw_legend(
                &mut contents,
                geometry,
                legend,
                &legend_text,
                inset,
                y + gap,
            );
        }
        if let Some(note) = geometry
            .note
            .as_deref()
            .filter(|note| !note.trim().is_empty())
        {
            let text = FigureText::new(&self.subtitle_font, small_size, 400, foot_ink);
            let lines = text.wrap(note, geometry.width);
            contents.push_str("<g data-rv-export=\"method\">");
            y = text.draw(&mut contents, &lines, inset, y + gap);
            contents.push_str("</g>");
        }
        let height = y + inset;
        let label = escape(&label);
        let lang = escape(&payload.lang);
        let background = output.colour(&payload.theme.surface, "none");
        let fonts = if matches!(output, SvgOutput::Browser { embed_fonts: true }) {
            fonts::svg_fonts(payload)
        } else {
            String::new()
        };
        format!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {width:.2} {height:.2}\" width=\"{width:.2}\" height=\"{height:.2}\" role=\"img\" xml:lang=\"{lang}\" aria-label=\"{label}\">{fonts}<rect width=\"100%\" height=\"100%\" fill=\"{background}\"/>{contents}</svg>"
        )
    }
}

/// Read standalone spacing from a projected chart, including older prepared payloads.
#[doc(hidden)]
pub fn figure_inset(payload: &Payload) -> f64 {
    payload.block[INSET]
        .as_f64()
        .unwrap_or_default()
        .clamp(0.0, 60.0)
}

fn escape(value: &str) -> String {
    let text: String = value
        .chars()
        .filter(|c| !c.is_control() || matches!(c, '\t' | '\n'))
        .collect();
    svg::escape(&text)
}
