//! Report CSS for settings that affect surrounding content.
pub(super) use richview_chart_spec::settings::MEDIUM;
use richview_chart_spec::settings::{LINES, step};
pub use richview_chart_spec::settings::{
    SETTINGS, STEPS, StepSetting, apply, frame_padding, step_index,
};
use serde_json::Value;

/// CSS for framed chart padding and the metric's rules (`lines`).
pub(super) fn css(merged: &Value) -> String {
    let mut css = String::new();
    css.push_str(&richview_chart_spec::css::figure_padding_css(merged));
    let lines = step(merged, "lines");
    if lines != MEDIUM {
        let px = |n: f64| {
            let scaled = ((n * LINES[lines]) * 2.0).round() / 2.0;
            let text = format!("{:.1}", scaled.max(1.0));
            format!("{}px", text.trim_end_matches('0').trim_end_matches('.'))
        };
        match merged
            .pointer("/components/metric/style")
            .and_then(Value::as_str)
        {
            Some("knockout") => {
                css.push_str(&format!(".rv-metric{{border-width:{}}}\n", px(2.0)));
            }
            Some("underline") => {}
            _ => css.push_str(&format!(
                ".rv-metric{{border-top-width:{0};border-bottom-width:{0}}}\n",
                px(1.0)
            )),
        }
    }
    css.push_str(&richview_chart_spec::css::figure_outline_css(merged));
    css
}
