//! CSS shared by report figures and standalone charts.

use serde_json::Value;
use std::collections::BTreeMap;

pub const RHYTHM: &str = "--rv-line:calc(var(--rv-size-base) * var(--rv-line-base));";
pub const BODY_TEXT: &str = concat!(
    "font:400 var(--rv-size-base)/var(--rv-line-base) var(--rv-font-text);",
    "text-rendering:optimizeLegibility;-webkit-font-smoothing:antialiased;",
);
pub const NOTICE: &str = "This chart cannot be displayed here: it needs JavaScript and WebGL.";

/// Refuse characters the style grammar cannot emit to a CSS declaration.
pub fn sink_refuses(value: &str) -> bool {
    value.contains([';', '{', '}', '<', '>', '\\', '@'])
        || value.to_ascii_lowercase().contains("url(")
}

pub const TEXT_PROPERTIES: [(&str, &str); 3] = [
    ("transform", "text-transform"),
    ("weight", "font-weight"),
    ("letter-spacing", "letter-spacing"),
];

pub fn text_rule(value: &Value, selector: &str, property: &str) -> Option<String> {
    let value = value
        .as_str()
        .map_or_else(|| value.to_string(), str::to_owned);
    (!sink_refuses(&value)).then(|| format!("{selector}{{{property}:{value}}}\n"))
}

pub fn font_rule(font: &str, selector: &str) -> String {
    format!("{selector}{{font-family:var(--rv-font-{font})}}\n")
}

/// Keep the same readout edge against the report or chart surface.
pub fn readout_edge(props: &BTreeMap<String, String>) -> Option<&'static str> {
    use richview_chart::color;
    let get = |name: &str| props.get(name).map(String::as_str);
    if get("--rv-shadow-float").is_some_and(|shadow| shadow.trim() != "none") {
        return None;
    }
    let panel = color::parse(get("--rv-bg-elev").or(get("--rv-bg"))?)?;
    let rule = color::parse(get("--rv-rule")?)?;
    let faint = color::parse(get("--rv-ink-faint")?)?;
    (color::contrast(faint, panel) > color::contrast(rule, panel)).then_some("--rv-ink-faint")
}

/// An icon-only action's name under it, in the readout's raised surface, hairline and face
/// (FEA-CH-42), square and casting no shadow, which STY-36 and STY-37 keep for the readout and
/// menus; hidden until hover or keyboard focus. Opacity keeps it the button's accessible name,
/// and it takes no pointer.
macro_rules! action_name {
    () => {
        "position:absolute;top:calc(100% + 6px);right:0;z-index:5;box-sizing:border-box;padding:4px 8px;white-space:nowrap;font:12px/1.35 var(--rv-font-ui,system-ui);color:var(--rv-ink);background:var(--rv-bg-elev,var(--rv-bg));border:1px solid var(--rv-rule);opacity:0;pointer-events:none"
    };
}

pub const FIGURE_CSS: &str = concat!(
    ".rv-chart{position:relative}",
    ".rv-chart--svg svg{display:block;width:100%;height:auto}",
    ".rv-chart__head{display:block;margin-bottom:.5rem}",
    // The title row holds the title and, at its right end, the action group (FEA-CH-43). The title
    // is set a tenth under the base size (Daniel, 9 Nov), still above the subtitle's small size.
    // A row wide enough for the group beside 15rem of title keeps the group there, and a long title
    // wraps beside it; a narrower figure on a wide screen sends the group under the title, where the
    // row gap undoes the group's lift to the title's first line (Daniel, 9 Nov: icons in
    // the title row if they fit, otherwise under the title).
    ".rv-chart__titlerow{display:flex;flex-wrap:wrap;align-items:flex-start;gap:.375rem 1rem}",
    // Shift only the painted title: a negative margin changes its flex width and can rewrap it
    // when the runtime measures its first glyph, moving the chart after hydration.
    ".rv-chart .rv-chart__title{flex:1 1 15rem;min-width:0;margin:0 0 .25rem;transform:translateX(calc(-1 * var(--rv-title-bearing,0px)));font:600 calc(var(--rv-size-base,1.125rem) * .9)/1.25 var(--rv-font-display,inherit)}",
    // A phone has no room for four icons beside a title and no line to give them (Daniel, 17 Nov:
    // "drop download image, download table icons, make sure there is no empty line for icons"). Up
    // to 600 px, where the chart takes its phone ratio, a figure shows Table and Expand alone;
    // Download PNG and CSV are in the expanded view (FEA-CH-44). The row never wraps there: the two
    // icons keep the right end of the title's first line and a long title wraps beside them, so
    // title, subtitle and plot follow each other, before the runtime wires the icons and without it.
    "@media (max-width:600px){.rv-chart__titlerow{flex-wrap:nowrap}.rv-chart__titlerow>.rv-chart__title{flex-basis:0}.rv-chart__titlerow>.rv-chart__actions>.rv-chart__action--png,.rv-chart__titlerow>.rv-chart__actions>.rv-chart__action--csv{display:none}}",
    ".rv-chart__subtitle{margin:0;font:var(--rv-size-small,14px)/1.45 var(--rv-font-text,inherit);color:var(--rv-ink-soft)}",
    ".rv-chart__frame{position:relative;width:100%;aspect-ratio:var(--rv-ratio,1.6);background:var(--rv-bg-chart,transparent)}",
    "@media screen{.rv-chart__frame{background:var(--rv-plot-background,var(--rv-bg-chart,transparent))}}",
    "@media (max-width:600px){.rv-chart__frame{aspect-ratio:var(--rv-ratio-phone,var(--rv-ratio,1.2))}.rv-chart__legend.rv-chart__legend--desktop{display:none}}",
    "@media (min-width:601px){.rv-chart__legend.rv-chart__legend--phone{display:none}}",
    // The focused chart's ring (STY-38): 2 px in the link colour, the accent where the style's
    // links are accent and ink in Hand-drawn. It is drawn by the frame itself so each side can
    // keep 3 px from the chart's text: the runtime sets `--rv-ring-*` from the geometry's text and
    // the text above and below the frame, and a side it has not placed sits 4 px outside. While an
    // arrow key has a mark selected, the canvas rings that mark instead (`data-rv-selected`).
    ".rv-chart__frame::after{position:absolute;inset:var(--rv-ring-top,-6px) var(--rv-ring-right,-6px) var(--rv-ring-bottom,-6px) var(--rv-ring-left,-6px);border:2px solid var(--rv-link,var(--rv-accent));pointer-events:none}",
    "figure.rv-chart .rv-chart__frame:focus-visible{outline:none}",
    // A pointer or a finger on the chart, Shift or Ctrl held for a pan or a zoom included, leaves
    // no ring: the runtime marks the frame `data-rv-pointed` until a key other than a modifier is
    // pressed on it or it loses focus, and only the keyboard's focus is ringed.
    "figure.rv-chart .rv-chart__frame:focus-visible:not([data-rv-selected]):not([data-rv-pointed])::after{content:\"\"}",
    // In the expanded view the chart's ring follows the reader's input, not each engine's guess:
    // after a pointer opened the dialog the chart holds focus without it, as Chromium and Firefox
    // already show it; once a key is pressed in the dialog, or after a keyboard open, the focused
    // chart shows it in every engine, Firefox included, which keeps a pointer's focus unringed
    // after keys.
    ".rv-chart-dialog[data-rv-pointer] figure.rv-chart .rv-chart__frame::after{content:none}",
    ".rv-chart-dialog:not([data-rv-pointer]) .rv-chart__frame:focus{outline:none}",
    ".rv-chart-dialog:not([data-rv-pointer]) .rv-chart__frame:focus:not([data-rv-selected]):not([data-rv-pointed])::after{content:\"\"}",
    ".rv-chart__frame>svg{display:block;width:100%;height:auto}",
    // A printed chart keeps the width it was laid out at, centred when it was narrowed.
    // Paper reserves no box: the frame is as tall as the drawing, so a narrowed chart leaves no blank band.
    ".rv-chart--print .rv-chart__frame{aspect-ratio:auto}",
    ".rv-chart--print .rv-chart__frame>svg{width:auto;max-width:100%;margin-inline:auto}",
    ".rv-chart__canvas{display:block;width:100%;min-height:240px;touch-action:pan-y pinch-zoom;-webkit-user-select:none;user-select:none}",
    // Touch pinches and pans the chart only in the expanded view (FEA-CH-49).
    ".rv-chart--expanded .rv-chart__canvas{touch-action:none}",
    // The overview strip after a zoom (FEA-CH-50).
    ".rv-chart__overview{position:relative;height:2.25rem;margin:.5rem 0 0;border-bottom:1px solid var(--rv-rule-soft,var(--rv-rule));touch-action:none;cursor:pointer}",
    ".rv-chart__overview>svg{position:absolute;inset:0;width:100%;height:100%;overflow:visible}",
    ".rv-chart__overview-window{position:absolute;top:-1px;bottom:-1px;min-width:4px;box-sizing:border-box;border:1px solid var(--rv-accent);border-radius:0;background:color-mix(in oklch,var(--rv-accent) 10%,transparent);cursor:grab}",
    ".rv-chart__overview-window:active{cursor:grabbing}",
    ".rv-chart__overview-window:focus-visible{outline:2px solid var(--rv-accent);outline-offset:2px}",
    "@media print{.rv-chart__overview{display:none}}",
    ".rv-chart__notice{position:absolute;inset:0;display:flex;align-items:center;justify-content:center;margin:0;padding:1rem;text-align:center;color:var(--rv-ink-soft);font:var(--rv-size-small,14px)/1.45 var(--rv-font-ui,system-ui);border:1px dashed var(--rv-rule)}",
    ".rv-chart__notice[hidden]{display:none}",
    // The loading state (ARC-05, docs/MOTION.md). While scripts run and a chart is not drawn yet,
    // its reserved box shows the site's tiny bar chart (STY-45) at its centre in the chart's soft
    // ink, rising and falling; it fades in only when drawing takes longer than 300 ms, and the
    // runtime's first frame replaces it. The notice is for readers without JavaScript or WebGL:
    // it shows when scripting is off, when the runtime finds it cannot draw (`data-rv-notice`),
    // and when the runtime has not started after 10 s.
    "@media (scripting:enabled){",
    ".rv-chart:not(.rv-chart--print)>.rv-chart__frame:not([data-rv-painted],[data-rv-notice])::before{content:\"\";position:absolute;left:50%;top:50%;width:22px;height:18px;margin:-9px 0 0 -11px;color:var(--rv-ink-soft);background:linear-gradient(currentColor,currentColor) 0 100%/4px 40% no-repeat,linear-gradient(currentColor,currentColor) 50% 100%/4px 70% no-repeat,linear-gradient(currentColor,currentColor) 100% 100%/4px 100% no-repeat;opacity:0;pointer-events:none;animation:rv-chart-loading-in 200ms cubic-bezier(.33,1,.68,1) 300ms forwards,rv-chart-loading .8s cubic-bezier(.4,0,.2,1) 300ms infinite alternate}",
    "html:not([data-rv-runtime]) .rv-chart:not(.rv-chart--print)>.rv-chart__frame:not([data-rv-painted],[data-rv-notice])::before{animation:rv-chart-loading-in 200ms cubic-bezier(.33,1,.68,1) 300ms forwards,rv-chart-loading .8s cubic-bezier(.4,0,.2,1) 300ms infinite alternate,rv-chart-late-out 1ms 10s forwards}",
    ".rv-chart__frame:not([data-rv-notice])>.rv-chart__notice{visibility:hidden}",
    "html:not([data-rv-runtime]) .rv-chart__frame>.rv-chart__notice{animation:rv-chart-late-in 1ms 10s forwards}",
    "}",
    "@keyframes rv-chart-loading-in{to{opacity:.6}}",
    "@keyframes rv-chart-loading{from{background-size:4px 30%,4px 90%,4px 50%}to{background-size:4px 90%,4px 40%,4px 100%}}",
    "@keyframes rv-chart-late-in{to{visibility:visible}}",
    "@keyframes rv-chart-late-out{to{visibility:hidden}}",
    // Reduced motion keeps the tiny chart still.
    "@media (prefers-reduced-motion:reduce){.rv-chart__frame::before{animation-iteration-count:1,0,1!important}}",
    ".rv-chart__method{margin:.5rem 0 0;color:var(--rv-ink-soft);font:var(--rv-size-small,14px)/1.45 var(--rv-font-text,inherit)}",
    ".rv-chart__actions{display:flex;flex-wrap:nowrap;gap:.25rem;margin-left:auto;min-height:2rem}",
    // The icons' centre is the title's first line's: half of its 1.25 line at .9 of the base size.
    ".rv-chart__titlerow>.rv-chart__actions{margin-top:calc(.5625 * var(--rv-size-base,1.125rem) - 16px)}",
    ".rv-chart__actions[data-rv-pending]{visibility:hidden}",
    // Reset zoom's reserved place: kept where a mouse can zoom, gone on a touch screen, where
    // zoom is in the expanded view; the runtime takes the button over.
    ".rv-chart__action--reset[data-rv-place]{visibility:hidden}",
    "@media not (any-pointer:fine){.rv-chart__action--reset[data-rv-place=zoom]{display:none}}",
    ".rv-chart__action{position:relative;display:inline-flex;align-items:center;justify-content:center;gap:.4rem}",
    ".rv-chart__action svg{width:18px;height:18px;flex:none;stroke-width:1.5}",
    // Quiet buttons (STY-42): the UI face in `ink-soft`, turning `ink` on hover and focus; a pressed toggle is underlined, never filled.
    ".rv-chart__action{font:var(--rv-size-small,14px)/1.2 var(--rv-font-ui,system-ui);color:var(--rv-ink-soft);background:transparent;border:0;border-radius:0;padding:.3rem .5rem;min-height:32px;min-width:32px;cursor:pointer}",
    ".rv-chart__action:hover,.rv-chart__action:focus-visible{color:var(--rv-ink)}",
    ".rv-chart__action:focus-visible{outline:2px solid var(--rv-accent);outline-offset:2px}",
    ".rv-chart__action[aria-pressed=true],.rv-chart__action[aria-expanded=true]{color:var(--rv-ink);text-decoration:underline;text-underline-offset:.25em;text-decoration-thickness:1.5px}",
    ".rv-chart__action[hidden]{display:none}",
    // The actions and Close are icons alone at every width (FEA-CH-43; Daniel, 9 Nov): the label is
    // the accessible name and shows as the action's name on hover and focus. Pressed,
    // Table's icon is underlined by a bar under it. Buttons that have words and no icon, as the
    // Table's "Show all", keep their words.
    ".rv-chart__actions .rv-chart__action,.rv-chart-dialog__close{font-size:0;gap:0;padding:.3rem}",
    ".rv-chart__actions .rv-chart__action[aria-pressed=true]{background:linear-gradient(currentColor,currentColor) 50% calc(50% + 12px)/18px 1.5px no-repeat}",
    ".rv-chart__legend{display:flex;flex-wrap:wrap;gap:.125rem .875rem;margin:0 0 .375rem}",
    ".rv-chart__legend-entry{display:inline-flex;align-items:center;gap:.4rem;margin:0;font:12px/1.3 var(--rv-font-ui,system-ui);color:var(--rv-ink);background:none;border:0;padding:.3rem 0;min-height:1.5rem}",
    "button.rv-chart__legend-entry{cursor:pointer}",
    ".rv-chart__legend-name{color:var(--rv-ink-soft)}.rv-chart__legend-entry:hover .rv-chart__legend-name{color:var(--rv-ink)}",
    ".rv-chart__legend-entry:focus-visible{outline:2px solid var(--rv-accent);outline-offset:2px}",
    ".rv-chart__legend-entry[aria-pressed=false]{opacity:.45;text-decoration:line-through}",
    ".rv-chart__swatch{display:inline-block;flex:none;width:9px;height:9px;background:var(--rv-swatch)}",
    ".rv-chart__swatch--line{width:14px;height:2px}",
    ".rv-chart__swatch--dot{border-radius:50%}",
    // A swatch that carries its series' hatch, dash or marker is that drawing (FEA-CH-57).
    ".rv-chart__swatch--cue{width:auto;height:auto;background:none;border-radius:0}",
    ".rv-chart__swatch--cue>svg{display:block}",
    ".rv-chart__readout{position:absolute;left:0;top:0;z-index:2;box-sizing:border-box;max-width:min(18rem,calc(100% - 16px));padding:8px;background:color-mix(in oklch,var(--rv-bg-elev,var(--rv-bg)) 100%,transparent);border:1px solid var(--rv-readout-rule,var(--rv-rule));border-radius:min(var(--rv-radius-s,4px),4px);box-shadow:var(--rv-shadow-float,none);font:12px/1.35 var(--rv-font-ui,system-ui);color:var(--rv-ink);font-variant-numeric:tabular-nums lining-nums;overflow-y:auto;overscroll-behavior:contain;scrollbar-width:thin;pointer-events:none}",
    // One labelled value shares a wrapping row with its heading (STY-41 amendment).
    ".rv-chart__readout--compact{display:flex;flex-wrap:wrap;align-items:baseline;gap:6px;padding:6px 8px}",
    ".rv-chart__readout--compact>p{min-width:0}",
    ".rv-chart__readout--compact .rv-chart__readout-line{gap:6px}",
    // Two name and value pairs on one row stand twice as far apart as a name from its value.
    ".rv-chart__readout--compact .rv-chart__readout-line:not(:last-child){margin-right:6px}",
    ".rv-chart__readout--compact .rv-chart__readout-value{margin-left:0}",
    // Between observations the readout glides; reduced motion moves it at once (FEA-CH-42).
    "@media (prefers-reduced-motion:no-preference){.rv-chart__readout{transition:transform 180ms cubic-bezier(.22,1,.36,1),opacity 100ms linear}}",
    ".rv-chart__readout--leaving{opacity:0;pointer-events:none}",
    ".rv-chart__readout[hidden]{display:none}",
    // Line-end names are buttons laid over the names the canvas draws (FEA-CH-27).
    ".rv-chart__names{position:absolute;inset:0;pointer-events:none;z-index:1}",
    // The target is at least 24 px square (WCAG 2.5.8): the padding the runtime sets on each side,
    // in --rv-pt, --rv-pr, --rv-pb and --rv-pl, is hit area only, so the hover tint and the focus
    // ring stay on the drawn name. The sides differ where the target keeps off a dot of its line.
    ".rv-chart__name{position:absolute;pointer-events:auto;box-sizing:border-box;margin:0;padding:var(--rv-pt,0) var(--rv-pr,0) var(--rv-pb,0) var(--rv-pl,0);border:0;border-radius:0;background:none;background-clip:content-box;color:transparent;font-size:1px;cursor:pointer}",
    ".rv-chart__name:hover{background-color:color-mix(in oklch,var(--rv-ink) 7%,transparent)}",
    ".rv-chart__name:focus-visible{outline:none}",
    ".rv-chart__name:focus-visible::after{content:\"\";position:absolute;left:var(--rv-pl,0);right:var(--rv-pr,0);top:var(--rv-pt,0);bottom:var(--rv-pb,0);border-radius:0;outline:2px solid var(--rv-accent);outline-offset:1px}",
    "@media print{.rv-chart__names{display:none}}",
    ".rv-chart__readout p{margin:0;display:flex;gap:.5rem;align-items:baseline}",
    ".rv-chart__readout-head{font-weight:600}",
    // A name (series, field or measure) is set in the soft ink and its value in the full ink, so
    // a row reads value first. The derived value that may follow a single mark's own is set the
    // same way (FEA-CH-40, STY-41 as assumed).
    ".rv-chart__readout-name{color:var(--rv-ink-soft)}",
    // Rows for the series behind an emphasised one step back with them (FEA-CH-52).
    ".rv-chart__readout-line--back{color:var(--rv-ink-soft)}",
    "@media (prefers-reduced-motion:no-preference){.rv-chart__readout-line{transition:color 150ms linear}}",
    ".rv-chart__readout-value{margin-left:auto;font-family:var(--rv-font-mono,ui-monospace)}",
    ".rv-chart__cue{width:9px;height:9px;flex:none;background:var(--rv-swatch)}",
    ".rv-chart__cue--decal{width:auto;height:auto;background:none;align-self:center}",
    ".rv-chart__cue--decal>svg{display:block}",
    // The Table (FEA-CH-45) is a box of its own directly under the chart, 24 rem high at most, whose
    // rows scroll under headings that stay at its top (table.css). Its one line, the count with
    // Show all beside it, is set as the table block's filter line is: the UI face in the soft ink,
    // small, a line and a quarter high, a quarter line above the rows. The report's paragraph
    // margin, which is more specific than a class, would otherwise put a band under the count.
    ".rv-chart__table{max-height:24rem;overflow:auto;margin-top:.5rem}",
    ".rv-chart__table .rv-chart__table-line{display:flex;flex-wrap:wrap;align-items:center;gap:0 1em;box-sizing:border-box;min-height:calc(var(--rv-line,1.75rem) * 1.25);margin:0 0 calc(var(--rv-line,1.75rem) * .25);font:var(--rv-size-small,14px)/1.45 var(--rv-font-ui,system-ui);color:var(--rv-ink-soft)}",
    ".rv-chart__table .rv-chart__table-status{margin:0;max-width:none;font:inherit;color:inherit;font-variant-numeric:lining-nums tabular-nums}",
    // Show all and Show more are the Table's own links, set as the table block sets its fold's
    // "Showing 10 of 64 rows" (table-elements.css): the link colour in the small mono face, on the
    // quiet buttons' 32 px target.
    ".rv-chart__table .rv-chart__all,.rv-chart__table .rv-chart__more{padding:.25rem 0;color:var(--rv-link);font-family:var(--rv-font-mono,ui-monospace);font-size:.8rem}",
    ".rv-chart__table .rv-chart__all:hover,.rv-chart__table .rv-chart__more:hover,.rv-chart__table .rv-chart__all:focus-visible,.rv-chart__table .rv-chart__more:focus-visible{text-decoration:underline;text-underline-offset:.2em}",
    ".rv-chart__table .rv-chart__more{margin-top:calc(var(--rv-line,1.75rem) * .25)}",
    ".rv-visually-hidden{position:absolute;width:1px;height:1px;margin:-1px;padding:0;overflow:hidden;clip:rect(0 0 0 0);clip-path:inset(50%);white-space:nowrap;border:0}",
    ".rv-chart-dialog{--rv-target:32px;width:min(96vw,1400px);max-width:none;max-height:92vh;border:1px solid var(--rv-rule);border-radius:0;background:var(--rv-bg);color:var(--rv-ink);padding:0}",
    ".rv-chart-dialog::backdrop{background:color-mix(in oklch,var(--rv-bg) 94%,transparent)}",
    ".rv-chart-dialog__head{position:sticky;top:0;z-index:4;display:flex;align-items:center;gap:1rem;padding:.75rem 1rem;background:var(--rv-bg);border-bottom:1px solid var(--rv-rule-soft,var(--rv-rule))}",
    // The head holds the chart's title and, under it, its subtitle, set as the inline figure sets
    // them; Close stays beside the pair.
    ".rv-chart-dialog__titles{flex:1;min-width:0}",
    ".rv-chart-dialog__title{margin:0;font:600 calc(var(--rv-size-base,1rem) * .9)/1.3 var(--rv-font-display,inherit)}",
    ".rv-chart-dialog__subtitle{margin:.125rem 0 0;font:var(--rv-size-small,14px)/1.45 var(--rv-font-text,inherit);color:var(--rv-ink-soft)}",
    ".rv-chart.rv-chart--expanded{margin:0;padding:1rem}",
    // On a phone the report's column keeps a 1rem margin each side (report.css, up to 640 px),
    // and the dialog, 96 % of the window wide with a 1 px border, keeps 2 % of the window, so the
    // expanded figure pads its sides only by what that leaves of 1rem: an upright chart is drawn
    // as wide as inline, its edges on the column's. The title row keeps its padding,
    // and so does the figure of a turned or short, wide dialog, whose actions sit in the title row
    // placed by that padding.
    "@media (max-width:640px){.rv-chart-dialog:not([data-rv-turned]):not([data-rv-short-wide]) .rv-chart.rv-chart--expanded{padding-left:max(0px,calc(1rem - 2vw - 1px));padding-right:max(0px,calc(1rem - 2vw - 1px))}}",
    // While the dialog scrolls, as to an open Table, its actions stay in reach directly under the
    // title row (FEA-CH-45); the runtime sets --rv-head-h to the title row's height. The band is
    // opaque, full width and keeps its spacing as padding, so what scrolls under it is hidden; at
    // rest the buttons sit where they did.
    ".rv-chart--expanded>.rv-chart__actions{position:sticky;top:var(--rv-head-h,0px);z-index:3;align-self:stretch;margin:-.5rem 0 0;padding:.5rem 0 .75rem;background:var(--rv-bg)}",
    // On a touch screen every target in the expanded view is at least 44 px in either orientation,
    // the one size a fingertip meets in the dialog (--rv-target, 32 px with a mouse, sizes the
    // icons of a title row that holds the actions): the actions and Close, the playback buttons,
    // options, select and scrubber, the legend's entries and the overview strip. The title row
    // and the action row give up padding so that the plot keeps its room. The inline figure keeps
    // its sizes.
    "@media (pointer:coarse){.rv-chart-dialog{--rv-target:44px}.rv-chart-dialog .rv-chart__action{min-width:44px;min-height:44px;justify-content:center}.rv-chart-dialog__head{padding-top:.25rem;padding-bottom:.25rem}.rv-chart-dialog .rv-chart--expanded>.rv-chart__actions{padding-bottom:.25rem}",
    ".rv-chart-dialog .rv-chart__control-button,.rv-chart-dialog .rv-chart__option,.rv-chart-dialog .rv-chart__select{min-width:44px;min-height:44px}",
    // A legend entry keeps its drawn size; its target reaches past the swatch and label to 44 px.
    // Its rows and the room above and below are as far apart as that reach, so neither a
    // neighbour nor the action row or the plot takes a tap meant for it.
    ".rv-chart-dialog .rv-chart__legend{row-gap:1.25rem;margin-top:.625rem;margin-bottom:.625rem}.rv-chart-dialog .rv-chart__controls+.rv-chart__legend{margin-top:0}.rv-chart-dialog .rv-chart__legend-entry{position:relative}.rv-chart-dialog .rv-chart__legend-entry::before{content:\"\";position:absolute;inset:min(0px,calc(50% - 22px))}",
    ".rv-chart-dialog .rv-chart__scrubber,.rv-chart-dialog .rv-chart__overview{height:44px}}",
    // On a phone held upright the dialog is laid out in landscape, the screen's height as its
    // width, and turned a quarter about the screen's centre (FEA-CH-68), when the runtime marks
    // it: only where the turned chart is drawn larger than upright.
    "@media ",
    richview_chart::turn_query!(),
    "{.rv-chart-dialog[data-rv-turned]{inset:auto;top:50%;left:50%;margin:0;width:min(96dvh,1400px);max-height:92dvw;transform:translate(-50%,-50%) rotate(90deg)}}",
    // The turned dialog's short side is the plot's height, as is the dialog's in a short, wide
    // window, which the runtime marks: a phone held sideways, a laptop zoomed to 200 %. Their actions leave their own row and sit in the head row, left of Close, as icons
    // of the pointer's target size; the DOM order stays as upright. They stay there while the
    // dialog scrolls: a row of no height, lifted by the margins into the head row (the title row's
    // height and the figure's padding) and held there as it sticks. The head row keeps a quarter
    // rem above and below whatever the pointer, the actions' offset, and Close keeps the top when
    // the title takes two lines.
    ".rv-chart-dialog[data-rv-turned] .rv-chart--expanded,.rv-chart-dialog[data-rv-short-wide] .rv-chart--expanded{position:static}",
    // A short, wide dialog takes 96 % of the window's height, as of its width: in a window that
    // short every row of the plot counts.
    ".rv-chart-dialog[data-rv-short-wide]{max-height:96dvh}",
    ".rv-chart-dialog[data-rv-turned] .rv-chart--expanded>.rv-chart__actions,.rv-chart-dialog[data-rv-short-wide] .rv-chart--expanded>.rv-chart__actions{--rv-actions-top:.25rem;top:var(--rv-actions-top);z-index:4;height:0;min-height:0;margin:calc(var(--rv-actions-top) - var(--rv-head-h,0px) - 1rem) 0 calc(var(--rv-head-h,0px) + 1rem - var(--rv-actions-top));padding:0 calc(1rem + var(--rv-target)) 0 0;background:none;align-items:flex-start;justify-content:flex-end;flex-wrap:nowrap}",
    ".rv-chart-dialog[data-rv-turned] .rv-chart-dialog__head,.rv-chart-dialog[data-rv-short-wide] .rv-chart-dialog__head{padding-top:.25rem;padding-bottom:.25rem}.rv-chart-dialog[data-rv-turned] .rv-chart-dialog__close,.rv-chart-dialog[data-rv-short-wide] .rv-chart-dialog__close{align-self:flex-start}",
    // A set width, not only a least one: engines size the row's content without the buttons'
    // least width, so the last button would overhang Close.
    ".rv-chart-dialog[data-rv-turned] .rv-chart__actions .rv-chart__action,.rv-chart-dialog[data-rv-short-wide] .rv-chart__actions .rv-chart__action,.rv-chart-dialog[data-rv-turned] .rv-chart-dialog__close,.rv-chart-dialog[data-rv-short-wide] .rv-chart-dialog__close{font-size:0;gap:0;padding:0;width:var(--rv-target);height:var(--rv-target);justify-content:center}",
    // There the subtitle costs the plot no height: it stands on the title's line, in the room the
    // title leaves, cut with an ellipsis where it does not all fit, and is left out when fewer
    // than 20 characters of it would show (the dialog still names the whole of it as its
    // description). On a phone held sideways one more line made the dialog scroll for most chart
    // types. Without script: the row wraps, the subtitle asks for at least 20ch and gives its
    // own line no height, so a subtitle sent to a second line is clipped away.
    ".rv-chart-dialog[data-rv-turned] .rv-chart-dialog__titles,.rv-chart-dialog[data-rv-short-wide] .rv-chart-dialog__titles{display:flex;flex-wrap:wrap;align-items:baseline;gap:0 .75rem;overflow:hidden;padding-right:calc(4 * var(--rv-target) + 3 * .375rem + .75rem)}",
    ".rv-chart-dialog[data-rv-turned] .rv-chart-dialog__title,.rv-chart-dialog[data-rv-short-wide] .rv-chart-dialog__title{flex:0 1 auto;min-width:0}.rv-chart-dialog[data-rv-turned] .rv-chart-dialog__subtitle,.rv-chart-dialog[data-rv-short-wide] .rv-chart-dialog__subtitle{flex:1 1 20ch;min-width:20ch;margin:0 0 -1.3em;line-height:1.3;white-space:nowrap;overflow:hidden;text-overflow:ellipsis}",
    // In a short, wide window an expanded chart narrowed to fit the dialog's height leaves width on
    // its sides. Its legend and note then stand in a column beside the plot, legend first, the
    // pair centred and top-aligned, and the plot takes the height they took. The column
    // is as wide as what it holds, up to 16rem with its gap and two fifths of the figure, so on
    // the smallest phone held sideways the plot keeps the larger share; the legend's entries wrap
    // in it. A zoomed chart's overview strip stays under the plot, the column beside both; all
    // else in the figure keeps its full row, and the action row lifted into the title row adds no
    // margin of the next row's to its own, as it did before the figure was a grid.
    ".rv-chart--expanded[data-rv-aside]{display:grid;grid-template-columns:1fr auto fit-content(min(17.5rem,40%)) 1fr;grid-auto-flow:row dense;align-items:start}",
    ".rv-chart--expanded[data-rv-aside]>*{grid-column:1/-1}.rv-chart--expanded[data-rv-aside]>:is(.rv-chart__frame,.rv-chart__overview){grid-column:2}.rv-chart--expanded[data-rv-aside]>.rv-chart__aside{grid-column:3;padding-left:1.5rem}",
    ".rv-chart--expanded[data-rv-aside]>.rv-chart__actions+*{margin-top:0}",
    // Beside the plot the legend is a column, one entry a row from the plot's top edge, as the pie's own key is, where that column
    // fits the room (the runtime marks it `data-rv-stack`): wrapped in the column's width it broke into rows of two and one.
    ".rv-chart-dialog .rv-chart__aside>.rv-chart__legend{margin:0 0 .75rem}.rv-chart-dialog .rv-chart__aside[data-rv-stack]>.rv-chart__legend{flex-direction:column;flex-wrap:nowrap;align-items:flex-start}.rv-chart-dialog .rv-chart__aside>.rv-chart__method{margin:0}",
    // Each icon shows its name on hover and on keyboard focus: the label under the button in the
    // readout's surface, faded in with the readout's motion, and still the button's accessible
    // name. A row at the right aligns each name to its button's right edge, and the
    // upright dialog's row, at the left, to its left edge, so no name leaves the figure or the
    // dialog. A tap shows none, since a touch screen keeps hover after the tap.
    ".rv-chart__action>span{",
    action_name!(),
    "}",
    ".rv-chart-dialog:not([data-rv-turned]):not([data-rv-short-wide]) .rv-chart--expanded>.rv-chart__actions .rv-chart__action>span{left:0;right:auto}",
    "@media (hover:hover){.rv-chart__action:hover>span{opacity:1}}",
    ".rv-chart__action:focus-visible>span{opacity:1}",
    "@media (prefers-reduced-motion:no-preference){.rv-chart__action>span{transition:opacity 120ms cubic-bezier(.22,1,.36,1)}}",
    // Each control row such a dialog wraps to takes its targets' height from the plot's, so the
    // scrubber starts at 5.5rem and takes what its row leaves: the playback and the options share
    // a row where they fit side by side.
    ".rv-chart-dialog[data-rv-turned] .rv-chart__playback,.rv-chart-dialog[data-rv-short-wide] .rv-chart__playback{flex:1 1 auto}.rv-chart-dialog[data-rv-turned] .rv-chart__scrubber,.rv-chart-dialog[data-rv-short-wide] .rv-chart__scrubber{width:5.5rem;flex:1 1 5.5rem}",
    ".rv-scroll-locked{overflow:hidden}",
    // Reader controls (FEA-BR-06, FEA-BR-34): one wrapping row above the plot in the UI face,
    // buttons with the active option in the accent, a restyled native select and a scrubber in
    // the rule and accent colours; the frame value keeps a fixed width.
    ".rv-chart__controls{display:flex;flex-wrap:wrap;align-items:center;gap:.5rem 1.25rem;margin:0 0 .75rem}",
    ".rv-chart__controls[data-rv-pending]{visibility:hidden}",
    ".rv-chart__control{display:inline-flex;flex-wrap:wrap;align-items:center;gap:.375rem;margin:0}",
    ".rv-chart__control-label{margin-right:.25rem;font:var(--rv-size-small,14px)/1.2 var(--rv-font-ui,system-ui);color:var(--rv-ink-soft)}",
    ".rv-chart__option,.rv-chart__control-button,.rv-chart__select{font:var(--rv-size-small,14px)/1.2 var(--rv-font-ui,system-ui);color:var(--rv-ink);background:transparent;border:1px solid var(--rv-rule);border-radius:0;min-height:2rem;cursor:pointer}",
    ".rv-chart__option{padding:.3rem .65rem}",
    ".rv-chart__option:hover,.rv-chart__control-button:hover,.rv-chart__select:hover{border-color:var(--rv-ink-soft)}",
    ".rv-chart__option[aria-pressed=true]{border-color:var(--rv-accent);color:var(--rv-accent);background:color-mix(in oklch,var(--rv-accent) 10%,transparent)}",
    ".rv-chart__control-button{display:inline-flex;align-items:center;justify-content:center;width:2rem;padding:0}",
    ".rv-chart__control-button svg{width:14px;height:14px}",
    ".rv-chart__control-button .rv-chart__pause,.rv-chart__control-button[aria-pressed=true] .rv-chart__play-shape{display:none}",
    ".rv-chart__control-button[aria-pressed=true] .rv-chart__pause{display:inline}",
    ".rv-chart__select{-webkit-appearance:none;appearance:none;padding:.3rem 1.75rem .3rem .65rem;background-image:linear-gradient(45deg,transparent 50%,currentColor 50%),linear-gradient(135deg,currentColor 50%,transparent 50%);background-position:calc(100% - 13px) 55%,calc(100% - 8px) 55%;background-size:5px 5px;background-repeat:no-repeat}",
    ".rv-chart__scrubber{-webkit-appearance:none;appearance:none;width:min(14rem,40vw);height:2rem;margin:0;background:transparent;cursor:pointer}",
    ".rv-chart__scrubber::-webkit-slider-runnable-track{height:2px;background:var(--rv-rule)}",
    ".rv-chart__scrubber::-moz-range-track{height:2px;background:var(--rv-rule)}",
    ".rv-chart__scrubber::-webkit-slider-thumb{-webkit-appearance:none;width:14px;height:14px;margin-top:-6px;border-radius:50%;background:var(--rv-accent);border:2px solid var(--rv-bg)}",
    ".rv-chart__scrubber::-moz-range-thumb{width:14px;height:14px;border-radius:50%;background:var(--rv-accent);border:2px solid var(--rv-bg)}",
    ".rv-chart__frame-value{display:inline-block;font:var(--rv-size-small,14px)/1.2 var(--rv-font-mono,ui-monospace);font-variant-numeric:tabular-nums;color:var(--rv-ink)}",
    ".rv-chart__option:focus-visible,.rv-chart__control-button:focus-visible,.rv-chart__select:focus-visible,.rv-chart__scrubber:focus-visible{outline:2px solid var(--rv-accent);outline-offset:2px}",
    // The state in words: printed and in PDF, where the controls are gone (FEA-BR-02).
    ".rv-chart__state{display:none;margin:0 0 .5rem;font:var(--rv-size-small,14px)/1.4 var(--rv-font-ui,system-ui);color:var(--rv-ink-soft)}",
    ".rv-chart--print .rv-chart__state{display:block}",
    "@media print{.rv-chart__controls{display:none}.rv-chart__state{display:block}}",
    "@media print{.rv-chart__frame::before{content:none!important}.rv-chart__actions,.rv-chart__readout,.rv-chart__notice{display:none}.rv-chart__legend-entry{text-decoration:none;opacity:1}.rv-chart{break-inside:avoid}}",
    // A browser lays the page out for paper after `beforeprint`, with no script in between, so a
    // chart drawn at the screen's width meets the printed column as it is: it scales down to fit,
    // in proportion, and its frame takes the drawing's height (FEA-CH-67, FEA-RP-34).
    "@media print{.rv-chart__canvas{max-width:100%!important;height:auto!important}.rv-chart__frame{height:auto!important}}",
);

/// The structure of a chart's figure: its frame, and where its title and description sit
/// (STY-01, STY-39). The default, a title over a description with the actions beside it, needs
/// no rules; any other placement lays the figure out as one column whose parts are ordered, with
/// the head's rows opened so each part moves on its own.
pub fn figure_css(c: &Value) -> String {
    let get = |name: &str| {
        c.pointer(&format!("/figure/{name}"))
            .and_then(Value::as_str)
    };
    let mut css = String::new();
    match get("frame") {
        // A shaded figure is a card: the Table's pinned headings take its surface (table.css).
        Some("shaded") => css.push_str(".rv-chart{--rv-table-surface:var(--rv-bg-chart);background:var(--rv-bg-chart);padding:1rem 1.25rem;border-radius:var(--rv-radius-m)}\n"),
        Some("outline") => css.push_str(".rv-chart{border:2px solid var(--rv-ink);padding:1rem 1.25rem}\n"),
        Some("rule-above") => css.push_str(".rv-chart{border-top:2px solid var(--rv-ink);padding-top:.75rem}\n"),
        _ => {}
    }
    // The expanded view is a dialog, not a page block: it keeps no frame of its own.
    if get("frame").is_some_and(|frame| frame != "none") {
        css.push_str(".rv-chart.rv-chart--expanded{border:0;background:none;border-radius:0;--rv-table-surface:var(--rv-bg)}\n");
    }
    let (title, description) = (get("title"), get("description"));
    if title.unwrap_or("above") != "above" || description.unwrap_or("above") != "above" {
        let order = |position: Option<&str>, above: u8, below: u8| {
            if position.unwrap_or("above") == "above" {
                above
            } else {
                below
            }
        };
        // The title row keeps its actions at its right end (FEA-CH-43); a title set below the
        // chart leaves them at the top right of the figure, where the expanded view has its own.
        css.push_str(&format!(
            ".rv-chart{{display:flex;flex-direction:column}}.rv-chart>*{{order:5}}.rv-chart .rv-chart__head{{display:contents}}.rv-chart .rv-chart__titlerow{{order:{}}}.rv-chart .rv-chart__subtitle{{order:{};flex:none}}.rv-chart--expanded>.rv-chart__actions{{order:3;align-self:flex-end;margin-left:0;justify-content:flex-end}}.rv-chart .rv-chart__method{{order:9}}\n",
            order(title, 1, 7),
            order(description, 2, 8),
        ));
        if title.unwrap_or("above") != "above" {
            css.push_str(".rv-chart .rv-chart__titlerow{display:contents}.rv-chart .rv-chart__titlerow>.rv-chart__title{order:7;flex:none;margin-top:calc(var(--rv-line) * .5)}.rv-chart .rv-chart__titlerow>.rv-chart__actions{order:3;align-self:flex-end;margin:0}\n");
            // A phone gives the icons no line of their own (Daniel, 17 Nov): up to 600 px the row
            // is whole again, under the chart, with the icons at the right end of the title's
            // first line as in every other style.
            css.push_str("@media (max-width:600px){.rv-chart .rv-chart__titlerow{display:flex;margin-top:calc(var(--rv-line) * .5)}.rv-chart .rv-chart__titlerow>.rv-chart__title{order:0;flex:1 1 0;margin-top:0}.rv-chart .rv-chart__titlerow>.rv-chart__actions{order:0;align-self:auto;margin:calc(.5625 * var(--rv-size-base,1.125rem) - 16px) 0 0 auto}}\n");
            // On paper the title and source note travel with the chart. Keep that unit compact
            // so the following text can fill the space left when the figure floats.
            css.push_str(concat!(
                "@media print{",
                ".rv-chart .rv-chart__titlerow,.rv-chart .rv-chart__titlerow>.rv-chart__title{margin-top:0}",
                ".rv-report__body .rv-chart + .rv-source{margin-top:calc(var(--rv-line) * .25)}",
                "}\n",
            ));
        }
    }
    if matches!(description, Some("below" | "below-boxed")) && title.unwrap_or("above") == "above" {
        css.push_str(".rv-chart .rv-chart__subtitle{margin-top:calc(var(--rv-line) * .5)}\n");
    }
    if description == Some("below-boxed") {
        css.push_str(
            ".rv-chart .rv-chart__subtitle{border:1px solid var(--rv-rule);padding:.5rem .75rem}\n",
        );
    }
    css
}

pub const TABLE_CSS: &str = include_str!("../assets/table.css");
pub const TABLE_ELEMENTS_CSS: &str = include_str!("../assets/table-elements.css");

/// Frame padding at the resolved style step.
pub fn figure_padding_css(merged: &Value) -> String {
    use crate::settings::{MEDIUM, PADDING, step};
    let mut css = String::new();
    let padding = step(merged, "padding");
    if padding != MEDIUM {
        let f = PADDING[padding];
        let rem = |n: f64| {
            let text = format!("{:.3}", n * f);
            format!("{}rem", text.trim_end_matches('0').trim_end_matches('.'))
        };
        match merged
            .pointer("/components/figure/frame")
            .and_then(Value::as_str)
        {
            Some("shaded" | "outline") => css.push_str(&format!(
                ".rv-chart{{padding:{} {}}}\n",
                rem(1.0),
                rem(1.25)
            )),
            Some("rule-above") => {
                css.push_str(&format!(".rv-chart{{padding-top:{}}}\n", rem(0.75)));
            }
            _ => {}
        }
    }
    css
}

/// Keep a chart border within its frame padding.
pub fn figure_outline_css(merged: &Value) -> String {
    let mut css = String::new();
    if merged
        .pointer("/components/figure/frame")
        .and_then(Value::as_str)
        == Some("outline")
    {
        // On screen the outline spends two pixels of its allowance on each side's border.
        let inline = 20.0 * crate::settings::frame_padding(merged) - 2.0;
        css.push_str(&format!(
            "@media screen{{.rv-chart:not(.rv-chart--expanded){{padding-inline:{inline}px}}}}\n"
        ));
    }
    css
}

/// An SVG path as a CSS image. The `view` box stretches to whatever size the background is
/// given, so a stroke drawn once follows its element's width (or height).
pub fn stroke_image(d: &str, view: (f64, f64, f64, f64), fill: &str) -> String {
    let svg = format!(
        "<svg xmlns='http://www.w3.org/2000/svg' viewBox='{} {} {} {}' preserveAspectRatio='none'><path fill='{fill}' d='{d}'/></svg>",
        view.0, view.1, view.2, view.3
    );
    let mut url = String::with_capacity(svg.len() + 40);
    url.push_str("url(\"data:image/svg+xml,");
    for ch in svg.chars() {
        match ch {
            '%' => url.push_str("%25"),
            '#' => url.push_str("%23"),
            '<' => url.push_str("%3C"),
            '>' => url.push_str("%3E"),
            '"' => url.push_str("%22"),
            ch => url.push(ch),
        }
    }
    url.push_str("\")");
    url
}

/// Set the same drawn stroke above a table's data rows.
pub fn pencil_table_css(selectors: &[&str], ink: &str) -> String {
    let rule = stroke_image(
        &richview_chart::pencil::rule("rule.table-head", 640.0, 8.0, 1.5),
        (0.0, 0.0, 640.0, 8.0),
        ink,
    );
    let header = selectors
        .iter()
        .map(|selector| format!("{selector} thead"))
        .collect::<Vec<_>>()
        .join(",");
    let cells = selectors
        .iter()
        .map(|selector| format!("{selector} thead th"))
        .collect::<Vec<_>>()
        .join(",");
    format!(
        "{cells}{{border-bottom:0}}{header}{{background:{rule} left bottom/100% 8px no-repeat;-webkit-print-color-adjust:exact;print-color-adjust:exact}}\n"
    )
}
