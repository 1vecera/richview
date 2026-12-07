//! The outline of a highlight on every built-in style (FEA-CH-53 as DRAFT-37 amends it): the style's
//! ink line over the paper line reads against the paper, light and dark, and draws the same two
//! lines on every style.

use richview_chart::color::{Oklch, contrast, parse};
use richview_chart::geometry::{Item, Rgba};
use richview_chart::interaction::outline as rule;
use richview_chart::outline::{OutlineInks, emphasised};
use richview_core::document::{RenderOptions, ReportFolder, render};
use richview_runtime::payload::Chart;

#[test]
fn the_outline_reads_against_the_paper_on_every_builtin_style_light_and_dark() {
    let block = r#"{"type":"bar","title":"A","encoding":{"x":"k","y":"v","color":"g"},"data":{"inline":[{"k":"X","g":"a","v":3},{"k":"X","g":"b","v":2},{"k":"Y","g":"a","v":5}]}}"#;
    let source = format!("---\ntitle: Contrast\n---\n\n```chart\n{block}\n```");
    let (mut dark_pages, mut light_pages) = (0, 0);
    for style in richview_core::builtin_style_names() {
        let options = RenderOptions {
            styles: vec![(*style).to_string()],
            report_folder: Some(ReportFolder {
                root: "contrast".into(),
                source: "report.rmd".into(),
                files: vec!["report.rmd".into()],
            }),
            ..Default::default()
        };
        let html = render(&source, &options).unwrap().html;
        let payload = html
            .split_once("data-rv-payload>")
            .unwrap()
            .1
            .split_once("</script>")
            .unwrap()
            .0;
        let chart = Chart::parse(payload).unwrap();
        let theme = &chart.payload.theme;
        let geometry = chart.geometry(640.0, &[], None);
        let inks = OutlineInks::new(theme, &geometry);
        let paper = Rgba::from_oklch(parse(&theme.surface).unwrap(), 1.0);
        dark_pages += usize::from(paper.oklch().l < 0.5);
        light_pages += usize::from(paper.oklch().l >= 0.5);
        // The ink line at the strength it settles on, seen against the paper line under it.
        let line = Oklch::from_srgb(std::array::from_fn(|i| {
            rule::INK_ALPHA * f64::from(inks.ink.0[i])
                + (1.0 - rule::INK_ALPHA) * f64::from(paper.0[i])
        }));
        let reach = contrast(line, paper.oklch());
        assert!(
            reach >= 4.5,
            "{style}: the outline reaches {reach}:1 on the paper"
        );
        // The same two lines on every mark of the chart, whatever the style; under a mark nearly
        // the ink's colour (Hand-drawn's) the paper line starts at the edge and is wider by the gap.
        let drawn = emphasised("bar", &geometry.panels[0], 0, &inks, 1.0).unwrap();
        // A bar on the plot's edge has its paper line open there, a path, not a box.
        let widths: Vec<f64> = drawn
            .iter()
            .filter_map(|item| match item {
                Item::Rect {
                    stroke: Some(stroke),
                    ..
                }
                | Item::Line { stroke, .. } => Some(stroke.width),
                _ => None,
            })
            .collect();
        let paper_widths = [
            rule::PAPER_WIDTH,
            rule::DARK_GAP + rule::PAPER_GAP + rule::PAPER_WIDTH,
        ];
        assert!(
            widths.len() == 2 && paper_widths.contains(&widths[0]) && widths[1] == rule::INK_WIDTH,
            "{style}: {widths:?}"
        );
    }
    assert!(
        dark_pages >= 1 && light_pages >= 1,
        "dark {dark_pages}, light {light_pages}"
    );
}
