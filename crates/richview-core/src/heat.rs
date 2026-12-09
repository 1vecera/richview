//! Heat in table cells (FEA-RP-69): the shade a numeric column's cells take by value. The colours
//! are the style's own heat colours (`chart.ramp` and `chart.negative-ramp`), mixed into the page
//! only as far as the page's ink keeps its contrast floor on them (STY-25), so the number a cell
//! prints is always the carrier and the shade never hides it. A cell names its strength as a
//! whole percent (`--rv-heat`) of the strongest shade, computed from the value the cell shows and
//! never from a finer one (FEA-CH-37).

use crate::style::ResolvedStyle;
use richview_chart::color::{self, Oklch};
use serde_json::Value;

/// The contrast `ink` keeps on the strongest shade: STY-25's floor for text, with room for the
/// rounding of the colour's CSS text.
const INK_FLOOR: f64 = 7.05;

/// The rules of heat cells. The shade is the strongest one at the cell's share, over whatever the
/// cell stands on; paper keeps it.
pub(crate) const HEAT_CSS: &str = ".rv-report__body td.rv-heat{background-color:color-mix(in oklch,var(--rv-heat-up) var(--rv-heat,0%),transparent);-webkit-print-color-adjust:exact;print-color-adjust:exact}\n.rv-report__body td.rv-heat--neg{background-color:color-mix(in oklch,var(--rv-heat-down) var(--rv-heat,0%),transparent)}\n.rv-report__body td.rv-heat.rv-heat--bar{--rv-bar:color-mix(in oklch,var(--rv-heat-up) 62%,transparent);--rv-bar-image:linear-gradient(90deg,transparent var(--rv-bar-from,0%),var(--rv-bar) var(--rv-bar-from,0%) var(--rv-bar-to,0%),transparent var(--rv-bar-to,0%));background-color:transparent;background-image:var(--rv-bar-image);background-repeat:no-repeat;background-origin:content-box;background-clip:content-box;background-size:100% 100%;background-size:100% min(100%,1.2lh)}\n.rv-report__body td.rv-heat--neg.rv-heat--bar{--rv-bar:color-mix(in oklch,var(--rv-heat-down) 62%,transparent)}\n.rv-report__body td.rv-heat.rv-heat--text{background-color:transparent;background-image:none;color:color-mix(in oklch,var(--rv-heat-text-up) var(--rv-heat,0%),var(--rv-heat-ink-up,var(--rv-ink)))}\n.rv-report__body td.rv-heat--neg.rv-heat--text{color:color-mix(in oklch,var(--rv-heat-text-down) var(--rv-heat,0%),var(--rv-heat-ink-down,var(--rv-ink)))}\n";

/// The strongest shade toward one of `stops` on `page`: the stop mixed into the page as far as
/// `ink` keeps its floor, and of those the one that stands out most from the page.
pub(crate) fn strongest(page: Oklch, ink: Oklch, stops: &[Oklch]) -> Option<Oklch> {
    stops
        .iter()
        .map(|stop| {
            let at = |t: f64| color::mix(page, *stop, t);
            if color::contrast(ink, at(1.0)) >= INK_FLOOR {
                return at(1.0);
            }
            // The page itself holds the floor, so the furthest mix that does is found by halving.
            let (mut low, mut high) = (0.0, 1.0);
            for _ in 0..24 {
                let mid = (low + high) / 2.0;
                if color::contrast(ink, at(mid)) >= INK_FLOOR {
                    low = mid;
                } else {
                    high = mid;
                }
            }
            at(low)
        })
        .max_by(|a, b| color::delta_e(page, *a).total_cmp(&color::delta_e(page, *b)))
}

/// The two strongest shades of a style, for values above and below a diverging scale's zero.
pub(crate) fn shades(style: &ResolvedStyle) -> Option<(Oklch, Oklch)> {
    let token = |name: &str| {
        style
            .custom_properties
            .get(&format!("--rv-{name}"))
            .and_then(|css| color::parse(css))
    };
    let stops = |key: &str| -> Vec<Oklch> {
        style
            .chart
            .get(key)
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .filter_map(color::parse)
            .collect()
    };
    let (page, ink) = (token("bg")?, token("ink")?);
    let up = strongest(page, ink, &stops("ramp"))
        .or_else(|| strongest(page, ink, &token("accent").into_iter().collect::<Vec<_>>()))?;
    let down = strongest(page, ink, &stops("negative-ramp"))
        .or_else(|| strongest(page, ink, &token("down").into_iter().collect::<Vec<_>>()))
        .unwrap_or(up);
    Some((up, down))
}

/// The colours that mark heat beside the shade itself: the legend's dots, held to 3:1 on
/// the page as a graphic is, and the number's own colour, held to 4.5:1 as text is (STY-25).
/// Each starts from the shade of its arm, so the dot, the coloured number and the shaded cell
/// name one colour. A data bar is the shade itself.
pub(crate) fn inks(style: &ResolvedStyle) -> Option<[Oklch; 4]> {
    let page = style
        .custom_properties
        .get("--rv-bg")
        .and_then(|css| color::parse(css))?;
    let (up, down) = shades(style)?;
    Some([
        color::with_contrast(up, page, 3.05),
        color::with_contrast(down, page, 3.05),
        color::with_contrast(up, page, 4.55),
        color::with_contrast(down, page, 4.55),
    ])
}

/// The least distance between the two arms' shades at which a reader tells them apart by colour.
const ARMS_APART: f64 = 0.04;

/// A style whose two arms are one colour, as Hand-drawn's graphite is, marks the negative arm
/// with a hatch instead, as its charts do: lines of the shade over a lighter fill, so the
/// darkest point behind a number is still the shade the ink keeps its floor on.
const HATCH_CSS: &str = ".rv-report__body td.rv-heat--neg{background-color:color-mix(in oklch,var(--rv-heat-down) calc(var(--rv-heat,0%)*.35),transparent);background-image:repeating-linear-gradient(135deg,color-mix(in oklch,var(--rv-heat-down) var(--rv-heat,0%),transparent) 0 1px,transparent 1px 5px)}";
const NO_HATCH_CSS: &str = ".rv-report__body td.rv-heat--neg{background-color:color-mix(in oklch,var(--rv-heat-down) var(--rv-heat,0%),transparent);background-image:none}";

/// Whether a style's negative arm needs the hatch to differ from its positive one.
pub(crate) fn hatched(style: &ResolvedStyle) -> bool {
    shades(style).is_some_and(|(up, down)| color::delta_e(up, down) < ARMS_APART)
}

/// The rules of heat cells and the custom properties they read, on screen and, when the page
/// prints with another cascade, on paper.
pub(crate) fn css(screen: &ResolvedStyle, paper: Option<&ResolvedStyle>) -> String {
    let declare = |style: &ResolvedStyle| {
        shades(style).map(|(up, down)| {
            let mut out = format!("--rv-heat-up:{};--rv-heat-down:{}", up.css(), down.css());
            if let Some([dot_up, dot_down, text_up, text_down]) = inks(style) {
                out.push_str(&format!(
                    ";--rv-heat-dot-up:{};--rv-heat-dot-down:{};--rv-heat-text-up:{};--rv-heat-text-down:{}",
                    dot_up.css(),
                    dot_down.css(),
                    text_up.css(),
                    text_down.css()
                ));
                // Coloured numbers mix from the page's ink toward the heat colour in OKLCH. The
                // ink is near grey, so it takes each arm's hue and the mix never sweeps through
                // the hues between them.
                if let Some(ink) = style
                    .custom_properties
                    .get("--rv-ink")
                    .and_then(|css| color::parse(css))
                {
                    let toward = |arm: Oklch| Oklch { h: arm.h, ..ink }.css();
                    out.push_str(&format!(
                        ";--rv-heat-ink-up:{};--rv-heat-ink-down:{}",
                        toward(text_up),
                        toward(text_down)
                    ));
                }
            }
            out
        })
    };
    let mut css = String::new();
    if let Some(declarations) = declare(screen) {
        css.push_str(&format!(":root{{{declarations}}}\n"));
    }
    css.push_str(HEAT_CSS);
    if hatched(screen) {
        css.push_str(HATCH_CSS);
        css.push('\n');
    }
    if let Some(paper) = paper
        && let Some(declarations) = declare(paper)
    {
        let arm = match (hatched(screen), hatched(paper)) {
            (false, true) => HATCH_CSS,
            (true, false) => NO_HATCH_CSS,
            _ => "",
        };
        css.push_str(&format!("@media print{{:root{{{declarations}}}{arm}}}\n"));
    }
    css
}

/// How far toward its strongest shade a marked cell's tint goes: clearly a mark, calmer than the
/// strongest heat, and like every shade short of where the ink would lose its floor.
const MARK_SHARE: f64 = 0.6;

/// How far toward the accent's strongest shade a highlighted column or row goes.
const BAND_SHARE: f64 = 0.28;

/// How far from the page, in OKLab distance, the tint of a mark or a band goes at most: a band
/// stays clearly lighter than a mark, so a marked cell inside a band still stands out.
const MARK_CEILING: f64 = 0.26;
const BAND_CEILING: f64 = 0.15;

/// How many tints a table tells its rules apart by: the mark rules that carry different labels
/// take one each, and so do the highlight rules, the first of each as it has always looked.
/// A fifth label starts over at the first tint.
pub(crate) const TINTS: usize = 4;

/// The tints after `first`, each the one that stands furthest from every tint chosen before it
/// among the style's series colours (the palette) at the strengths `strengths` give, mixed into
/// the page as far as the page's ink keeps its floor and no further from the page than `ceiling`.
/// The first tint's own strength is `share`; a tint at a stronger one is told apart where two
/// series colours alone are too faint to be. The palette is the style's own, so a brand colour
/// and the scheme reach every tint (INT-28).
fn further_tints(
    page: Oklch,
    ink: Oklch,
    palette: &[Oklch],
    first: Option<Oklch>,
    share: f64,
    ceiling: f64,
) -> Vec<Oklch> {
    let mut candidates: Vec<Oklch> = Vec::new();
    for colour in palette {
        let Some(strong) = strongest(page, ink, std::slice::from_ref(colour)) else {
            continue;
        };
        for step in TINT_STEPS {
            let tint = color::mix(page, strong, (share * step).min(1.0));
            if color::delta_e(page, tint) <= ceiling {
                candidates.push(tint);
            }
        }
    }
    let mut chosen: Vec<Oklch> = first.into_iter().collect();
    let mut out = Vec::new();
    while out.len() + 1 < TINTS && !candidates.is_empty() {
        let apart = |c: &Oklch| {
            chosen
                .iter()
                .map(|other| color::delta_e(*c, *other))
                .fold(f64::INFINITY, f64::min)
        };
        let best = (0..candidates.len())
            .max_by(|&a, &b| apart(&candidates[a]).total_cmp(&apart(&candidates[b])))
            .expect("a candidate is left");
        let pick = candidates.remove(best);
        chosen.push(pick);
        out.push(pick);
    }
    out
}

/// The strengths a tint after the first may take, as multiples of the first's.
const TINT_STEPS: [f64; 4] = [0.8, 1.0, 1.4, 1.8];

/// The colours a dense table reads (FEA-RP-19, FEA-RP-69): the mark tint, toward the style's
/// `up` colour and capped where `ink` keeps its floor, and the first eight series colours of the
/// style's palette for headings that name entities, as charts colour them.
fn dense_tokens(style: &ResolvedStyle, palette: &[String]) -> String {
    let token = |name: &str| {
        style
            .custom_properties
            .get(&format!("--rv-{name}"))
            .and_then(|css| color::parse(css))
    };
    let mut out = String::new();
    if let (Some(page), Some(ink)) = (token("bg"), token("ink")) {
        let toward: Vec<Oklch> = token("up")
            .or_else(|| token("accent"))
            .into_iter()
            .collect();
        let series: Vec<Oklch> = palette
            .iter()
            .take(8)
            .filter_map(|colour| color::parse(colour))
            .collect();
        let mark = strongest(page, ink, &toward).map(|strong| color::mix(page, strong, MARK_SHARE));
        if let Some(mark) = mark {
            out.push_str(&format!("--rv-mark:{};", mark.css()));
        }
        // The marks of other labels take the series colours the first mark is furthest from.
        for (slot, tint) in further_tints(page, ink, &series, mark, MARK_SHARE, MARK_CEILING)
            .iter()
            .enumerate()
        {
            out.push_str(&format!("--rv-mark-{}:{};", slot + 1, tint.css()));
        }
        // The band behind a highlighted column or row: the style's accent, far lighter than a
        // mark, so a marked cell inside a band still stands out. The bands of other labels
        // are chosen as the marks' are.
        let accent: Vec<Oklch> = token("accent").into_iter().collect();
        let band = strongest(page, ink, &accent).map(|strong| color::mix(page, strong, BAND_SHARE));
        if let Some(band) = band {
            out.push_str(&format!("--rv-hl:{};", band.css()));
        }
        for (slot, tint) in further_tints(page, ink, &series, band, BAND_SHARE, BAND_CEILING)
            .iter()
            .enumerate()
        {
            out.push_str(&format!("--rv-hl-{}:{};", slot + 1, tint.css()));
        }
    }
    for (slot, colour) in palette.iter().take(8).enumerate() {
        if let Some(parsed) = color::parse(colour) {
            out.push_str(&format!("--rv-entity-{slot}:{};", parsed.css()));
        }
    }
    out
}

/// The rules of dense tables and the colours they read, on screen and on paper.
pub(crate) fn dense_css(
    screen: &ResolvedStyle,
    screen_palette: &[String],
    paper: Option<(&ResolvedStyle, &[String])>,
) -> String {
    let mut css = format!(
        ":root{{{}}}\n{DENSE_CSS}",
        dense_tokens(screen, screen_palette)
    );
    if let Some((paper, palette)) = paper {
        css.push_str(&format!(
            "@media print{{:root{{{}}}}}\n",
            dense_tokens(paper, palette)
        ));
    }
    css
}

/// Column groups, stubs, sections, compact density, marks, icons, the legend, a pivot's
/// readout, the sort line and the phone layout (FEA-RP-19). Every colour is a style token, and
/// every rule is scoped to a dense table. The wrapper is positioned so that a cell's visually
/// hidden words stay inside its scroll box instead of widening a phone's page.
const DENSE_CSS: &str = r#".rv-report__body .rv-table--dense{position:relative}
.rv-table--dense .rv-table__desc{display:block;font:400 var(--rv-size-small)/1.4 var(--rv-font-text);color:var(--rv-ink-soft);padding-block-start:.2em;text-wrap:pretty}
.rv-report__body .rv-table--dense :is(th,td).rv-table__gs{padding-inline-start:1.4em}
.rv-report__body .rv-table--dense tr.rv-table__groups>:is(th,td){border-bottom:0;padding-block-end:.35em}
.rv-report__body .rv-table--dense th.rv-table__group{position:relative;text-align:center;font-size:.86em;letter-spacing:.06em;text-transform:uppercase;white-space:nowrap}
.rv-table--dense th.rv-table__group::after{content:"";position:absolute;inset-inline:1.1em 0;bottom:0;height:2px;background:var(--rv-rule)}
.rv-table--dense:has(.rv-table__entity) th.rv-table__group::after{display:none}
.rv-report__body .rv-table--dense th.rv-table__entity{position:relative;padding-block-start:.6em}
.rv-table--dense th.rv-table__entity::before{content:"";position:absolute;inset-inline:0;top:0;height:3px;background:var(--rv-entity)}
.rv-table--dense th.rv-table__entity.rv-table__gs::before{inset-inline-start:1.1em}
.rv-report__body .rv-table--dense :is(tbody,tfoot) th{font-weight:600;text-align:start;color:var(--rv-ink)}
.rv-report__body .rv-table--dense tbody th.rv-table__stub[data-rv-label]{font-weight:400;color:var(--rv-ink-soft);white-space:nowrap}
.rv-report__body .rv-table--dense th.rv-table__repeat{color:transparent}
.rv-report__body .rv-table--stubs tbody tr:has(+tr:not([data-rv-start],.rv-table__band))>*{border-bottom-color:var(--rv-rule-soft,var(--rv-rule))}
.rv-report__body .rv-table--stubs tbody tr:has(+tr:not([data-rv-start],.rv-table__band))>th.rv-table__outer{border-bottom-color:transparent}
.rv-report__body .rv-table--dense tr.rv-table__band>th{text-align:start;font-size:.86em;letter-spacing:.05em;text-transform:uppercase;color:var(--rv-ink-soft);background:var(--rv-bg-elev);padding-block:.45em}
.rv-table--dense tr.rv-table__band>th>span{position:sticky;inset-inline-start:.75em}
.rv-report__body .rv-table--dense tr.rv-table__subtotal>*{font-weight:600;border-top:1px solid var(--rv-ink-faint,var(--rv-rule))}
.rv-report__body .rv-table--dense td.rv-table__totalcol{font-weight:600}
.rv-report__body .rv-table--dense .rv-table__sec{position:absolute;width:1px;height:1px;padding:0;margin:-1px;overflow:hidden;clip-path:inset(50%);white-space:nowrap;border:0}
.rv-report__body .rv-table--dense[data-rv-flat] .rv-table__sec{position:static;width:auto;height:auto;margin:0;overflow:visible;clip-path:none;padding:calc(.5em * var(--rv-density)) .75em;border-bottom:1px solid var(--rv-rule)}
.rv-report__body .rv-table--compact[data-rv-flat] .rv-table__sec{padding:calc(.32em * var(--rv-density)) .45em}
.rv-report__body .rv-table--dense[data-rv-flat] td.rv-table__sec{color:var(--rv-ink-soft);font-size:.9em}
.rv-report__body .rv-table--dense[data-rv-flat] tr.rv-table__band{display:none}
.rv-report__body .rv-table--compact table>:is(thead,tbody,tfoot){font-size:calc(var(--rv-size-small) * .94);line-height:1.3}
.rv-report__body .rv-table--compact :is(th,td){padding:calc(.32em * var(--rv-density)) .45em}
.rv-report__body .rv-table--compact :is(th,td).rv-table__gs{padding-inline-start:1em}
.rv-table--compact th.rv-table__group::after,.rv-table--compact th.rv-table__entity.rv-table__gs::before{inset-inline-start:.8em}
.rv-report__body .rv-table--compact thead th{vertical-align:bottom}
.rv-report__body .rv-table--dense :is(td,th).rv-table__hl:not(.rv-heat,.rv-table__em--background),.rv-report__body .rv-table--dense tr.rv-table__hl-row>:is(td,th):not(.rv-heat,.rv-table__em--background){background-image:linear-gradient(var(--rv-hl),var(--rv-hl));background-repeat:no-repeat;background-position:left top;background-size:100% 100%;-webkit-print-color-adjust:exact;print-color-adjust:exact}
.rv-report__body .rv-table--dense td.rv-heat--text.rv-table__hl:not(.rv-table__em--background),.rv-report__body .rv-table--dense tr.rv-table__hl-row>td.rv-heat--text:not(.rv-table__em--background){background-image:linear-gradient(var(--rv-hl),var(--rv-hl));background-repeat:no-repeat;background-position:left top;background-size:100% 100%}
.rv-report__body .rv-table--dense td.rv-heat--bar.rv-table__hl:not(.rv-table__em--background),.rv-report__body .rv-table--dense tr.rv-table__hl-row>td.rv-heat--bar:not(.rv-table__em--background){background-image:var(--rv-bar-image),linear-gradient(var(--rv-hl),var(--rv-hl));background-repeat:no-repeat;background-origin:content-box,padding-box;background-clip:content-box,border-box;background-position:0 0,left top;background-size:100% 100%,100% 100%;background-size:100% min(100%,1.2lh),100% 100%}
.rv-report__body .rv-table--dense tr.rv-table__hl-row:not(.rv-table__hs1,.rv-table__hs2,.rv-table__hs3):has(+tr.rv-table__hl-row:not(.rv-table__hs1,.rv-table__hs2,.rv-table__hs3))>*{border-bottom-color:var(--rv-hl)}
.rv-report__body .rv-table--dense tr.rv-table__hl-row.rv-table__hs1:has(+tr.rv-table__hl-row.rv-table__hs1)>*{border-bottom-color:var(--rv-hl)}
.rv-report__body .rv-table--dense tr.rv-table__hl-row.rv-table__hs2:has(+tr.rv-table__hl-row.rv-table__hs2)>*{border-bottom-color:var(--rv-hl)}
.rv-report__body .rv-table--dense tr.rv-table__hl-row.rv-table__hs3:has(+tr.rv-table__hl-row.rv-table__hs3)>*{border-bottom-color:var(--rv-hl)}
.rv-table__hs1{--rv-hl:var(--rv-hl-1)}
.rv-table__hs2{--rv-hl:var(--rv-hl-2)}
.rv-table__hs3{--rv-hl:var(--rv-hl-3)}
.rv-table__ms1{--rv-mark:var(--rv-mark-1)}
.rv-table__ms2{--rv-mark:var(--rv-mark-2)}
.rv-table__ms3{--rv-mark:var(--rv-mark-3)}
.rv-report__body .rv-table--dense td.rv-table__mark.rv-table__em--background{background-color:var(--rv-mark);-webkit-print-color-adjust:exact;print-color-adjust:exact}
.rv-report__body .rv-table--dense :is(td,th).rv-table__em--bold,.rv-report__body .rv-table--dense tbody tr.rv-table__em--bold>:is(td,th),.rv-report__body .rv-table--dense tbody tr.rv-table__em--bold>th.rv-table__stub[data-rv-label]{font-weight:650}
.rv-report__body .rv-table--dense :is(td,th).rv-table__em--italic,.rv-report__body .rv-table--dense tbody tr.rv-table__em--italic>:is(td,th){font-style:italic}
.rv-report__body .rv-table--dense td.rv-heat.rv-table__mark.rv-table__em--background:not(.rv-heat--bar,.rv-heat--text){background-color:color-mix(in oklch,var(--rv-heat-up) var(--rv-heat,0%),transparent);box-shadow:inset 0 0 0 1.5px var(--rv-ink)}
.rv-report__body .rv-table--dense td.rv-heat--neg.rv-table__mark.rv-table__em--background:not(.rv-heat--bar,.rv-heat--text){background-color:color-mix(in oklch,var(--rv-heat-down) var(--rv-heat,0%),transparent)}
.rv-report__body .rv-table--dense td.rv-table__spark{white-space:nowrap}
.rv-table--dense .rv-table__spark svg{display:inline-block;inline-size:4.2em;block-size:1.12em;vertical-align:middle;overflow:visible;color:var(--rv-entity-0,var(--rv-accent))}
.rv-table--dense .rv-table__spark polyline{fill:none;stroke:currentColor;stroke-width:1.4px;stroke-linejoin:round;stroke-linecap:round;vector-effect:non-scaling-stroke}
.rv-table--dense .rv-table__spark :is(rect,circle){fill:currentColor}
.rv-table--dense .rv-table__spark--bars rect{opacity:.75}
.rv-table__dot{display:inline-block;inline-size:.62em;block-size:.62em;border-radius:50%;margin-inline:.1em .25em;vertical-align:.02em;-webkit-print-color-adjust:exact;print-color-adjust:exact}
.rv-table__dot--up{background:var(--rv-heat-dot-up,var(--rv-heat-up))}
.rv-table__dot--down{background:var(--rv-heat-dot-down,var(--rv-heat-down))}
.rv-table--dense .rv-table__icon{display:inline-block;width:.72em;height:.72em;fill:currentColor;margin-inline-end:.3em;vertical-align:-.02em}
.rv-table--dense .rv-table__icon--good{color:var(--rv-up)}
.rv-table--dense .rv-table__icon--bad{color:var(--rv-down)}
.rv-table--dense .rv-table__icon--mark{color:var(--rv-accent)}
.rv-table--dense .rv-table__note{display:inline-block;inline-size:0;white-space:nowrap;vertical-align:baseline}
.rv-table--dense .rv-table__note .rv-table__icon{width:.6em;height:.6em;margin:0;margin-inline-start:.14em;vertical-align:.22em}
.rv-report__body .rv-table--note-end :is(th,td):last-child{padding-inline-end:max(.75em,calc(.06em + .74em * var(--rv-notes,1)))}
.rv-report__body .rv-table--compact.rv-table--note-end :is(th,td):last-child{padding-inline-end:calc(.06em + .74em * var(--rv-notes,1))}
.rv-table__legend{margin:.6em 0 0;font:400 var(--rv-size-small)/1.5 var(--rv-font-ui,var(--rv-font-text));color:var(--rv-ink-soft);display:flex;flex-wrap:wrap;gap:.3em 1.4em}
.rv-table__ramp-end{white-space:nowrap}
.rv-table__swatch{inline-size:1.8em;block-size:1.1em;padding:0}
.rv-table__key{display:inline-flex;align-items:center;gap:.4em;max-inline-size:100%}
.rv-table__key-text{min-inline-size:0}
.rv-table__ramp{display:inline-block;width:5em;height:.7em;border-radius:2px;background:linear-gradient(90deg,transparent,var(--rv-heat-up));box-shadow:inset 0 0 0 1px var(--rv-rule);-webkit-print-color-adjust:exact;print-color-adjust:exact}
.rv-table__ramp--diverging{background:linear-gradient(90deg,var(--rv-heat-down),transparent 50%,var(--rv-heat-up))}
.rv-table__chip{display:inline-flex;align-items:center;padding:.05em .45em;border-radius:var(--rv-radius-s,3px);color:var(--rv-ink);font-variant-numeric:tabular-nums}
.rv-table__chip.rv-table__em--background{background:var(--rv-mark);-webkit-print-color-adjust:exact;print-color-adjust:exact}
.rv-table__chip.rv-table__em--bold{font-weight:650}
.rv-table__chip.rv-table__em--italic{font-style:italic}
.rv-table__chip.rv-table__band-chip{background:var(--rv-hl);-webkit-print-color-adjust:exact;print-color-adjust:exact}
.rv-table__chip .rv-table__icon{margin:0}
.rv-report__body .rv-table--dense td[data-rv-tip]{position:relative}
@media (hover:hover){.rv-table--dense td[data-rv-tip]:hover::after{content:attr(data-rv-tip);position:absolute;z-index:3;bottom:calc(100% + 4px);inset-inline-end:0;font:400 var(--rv-size-small)/1.4 var(--rv-font-ui,var(--rv-font-text));color:var(--rv-ink);background:var(--rv-bg);border:1px solid var(--rv-rule);box-shadow:var(--rv-shadow-float,0 4px 16px oklch(0% 0 0/.12));border-radius:var(--rv-radius-m,6px);padding:.4em .6em;white-space:nowrap;text-align:start;pointer-events:none}}
.rv-table__sorting{display:flex;flex-wrap:wrap;justify-content:space-between;align-items:center;gap:.25em 1em;margin:0 0 .4em;font:400 var(--rv-size-small)/1.4 var(--rv-font-ui,var(--rv-font-text));color:var(--rv-ink-soft)}
.rv-table__sorting[hidden]{display:none}
.rv-table__sorting b{font-weight:600;color:var(--rv-ink)}
.rv-table__sorting label{display:inline-flex;align-items:center;gap:.35em;color:var(--rv-ink);white-space:nowrap;cursor:pointer}
.rv-table__sorting input{accent-color:var(--rv-link);margin:0}
@media screen and (max-width:640px){.rv-report__body .rv-table--dense .rv-table__outer{display:none}.rv-report__body .rv-table--dense :is(th.rv-table__stub,th.rv-table__stubhead,td.rv-table__pin):not(.rv-table__outer){position:sticky;inset-inline-start:0;z-index:1;background:var(--rv-bg);box-shadow:6px 0 6px -6px color-mix(in oklch,var(--rv-ink) 30%,transparent)}.rv-report__body .rv-table--stubs :is(tr[data-rv-start],tfoot tr,.rv-table__total tr) th.rv-table__stub[data-rv-label]::before{content:attr(data-rv-label);display:block;font-weight:600;color:var(--rv-ink);white-space:normal}.rv-report__body .rv-table--stubs tbody tr[data-rv-start]>*{vertical-align:bottom}.rv-report__body .rv-table--stubs tbody tr:has(+tr:not([data-rv-start],.rv-table__band))>th.rv-table__stub{border-bottom-color:var(--rv-rule-soft,var(--rv-rule))}}
@media print{.rv-table__sorting{display:none}.rv-report__body .rv-table--dense td[data-rv-tip]:hover::after{display:none}}
"#;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_strongest_shade_keeps_the_ink_floor_and_leaves_the_page() {
        let page = Oklch::new(0.99, 0.0, 0.0);
        let ink = Oklch::new(0.2, 0.0, 0.0);
        let ramp = [
            Oklch::new(0.94, 0.012, 255.0),
            Oklch::new(0.67, 0.08, 256.0),
            Oklch::new(0.37, 0.115, 258.0),
        ];
        let shade = strongest(page, ink, &ramp).expect("a shade");
        assert!(color::contrast(ink, shade) >= 7.0);
        assert!(color::delta_e(page, shade) > 0.1, "a shade a reader sees");
        // A dark page with pale ink is capped from the other side.
        let (page, ink) = (Oklch::new(0.2, 0.02, 262.0), Oklch::new(0.96, 0.0, 0.0));
        let shade = strongest(page, ink, &[Oklch::new(0.80, 0.10, 255.0)]).expect("a shade");
        assert!(color::contrast(ink, shade) >= 7.0);
        assert!(shade.l > page.l);
    }

    #[test]
    fn ink_keeps_its_floor_on_both_shades_in_every_style_on_screen_and_paper() {
        let mut cascades: Vec<String> = crate::style::builtin_style_names()
            .iter()
            .chain(&["midnight", "chalk"])
            .map(|name| format!("preset: {name}\n"))
            .collect();
        cascades.push("preset: air\ncolors:\n  brand: \"#8E2C3A\"\n".into());
        cascades.push(
            "preset: scientific\ncolors:\n  brand: \"#E0A040\"\n  background: \"#0B1630\"\n".into(),
        );
        let hand_drawn =
            crate::style::resolve_styles(&["preset: hand-drawn\n".into()], &mut vec![]);
        assert!(css(&hand_drawn, None).contains("repeating-linear-gradient"));
        let sleek = crate::style::resolve_styles(&["preset: sleek\n".into()], &mut vec![]);
        assert!(!css(&sleek, None).contains("repeating-linear-gradient"));
        for source in cascades {
            let refs = vec![source.clone()];
            let screen = crate::style::resolve_styles(&refs, &mut vec![]);
            let (paper, _) = crate::style::print_cascade(&refs, &screen);
            for (medium, style) in [("screen", Some(&screen)), ("paper", paper.as_ref())] {
                let Some(style) = style else { continue };
                let token = |name: &str| {
                    color::parse(&style.custom_properties[&format!("--rv-{name}")]).unwrap()
                };
                let (page, ink) = (token("bg"), token("ink"));
                let (up, down) = shades(style).unwrap_or_else(|| panic!("{source}: no shades"));
                for (arm, shade) in [("up", up), ("down", down)] {
                    // The shade is read back from its CSS text, as a browser reads it.
                    let shade = color::parse(&shade.css()).unwrap();
                    let contrast = color::contrast(ink, shade);
                    assert!(
                        contrast >= 7.0,
                        "{source:?} {medium} {arm}: ink {contrast:.2}:1"
                    );
                    assert!(
                        color::delta_e(page, shade) >= 0.04,
                        "{source:?} {medium} {arm}: the shade is too close to the page"
                    );
                }
                // Arms of one colour differ by the hatch.
                assert_eq!(
                    hatched(style),
                    color::delta_e(up, down) < ARMS_APART,
                    "{source:?} {medium}"
                );
            }
        }
    }
}
