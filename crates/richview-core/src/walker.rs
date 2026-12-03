//! Report context for the shared registry walk.
use crate::Diagnostic;
use crate::registry::{self, FRONTMATTER, LAYOUTS, TAGS};
use richview_chart_spec::walker::{self, Rules};
use serde_json::Value;

pub(crate) use walker::{Root, expected, nearest};

const RULES: Rules = Rules {
    retired: |scope, path| registry::retired(scope, path).map(|entry| (entry.code, entry.fix)),
    retired_value: |scope, path, value| {
        registry::retired_value(scope, path, value)
            .map(|entry| (entry.value, entry.replacement, entry.unit))
    },
    valid_color: crate::style::valid_color,
};

pub(crate) fn check(root: Root<'_>, value: &mut Value) -> Vec<Diagnostic> {
    let fields = match root {
        Root::Block(tag) => match TAGS.iter().chain(LAYOUTS).find(|entry| entry.name == tag) {
            Some(entry) => entry.fields,
            None => return vec![],
        },
        Root::Frontmatter => FRONTMATTER,
    };
    walker::check(root, fields, &RULES, &[], value)
}

pub(crate) fn field_issues(tag: &str, value: &Value, line: usize) -> Vec<Diagnostic> {
    walker::field_issues(tag, value, Some(line))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn codes(diagnostics: &[Diagnostic]) -> Vec<(&str, &str)> {
        diagnostics
            .iter()
            .map(|d| (d.code.as_str(), d.path.as_str()))
            .collect()
    }

    #[test]
    fn unknown_keys_at_any_depth_warn_name_the_nearest_key_and_are_dropped() {
        let mut chart = json!({
            "type": "bar", "title": "T", "titel": "Revenue", "data": {"inline": [{"m": "Jan", "v": 1}]},
            "encoding": {"x": "m", "y": "v", "colour": "m"},
            "axes": {"y": {"formt": "percent"}},
            "_renderHeight": 900,
            "annotations": [{"kind": "point", "at": {"m": "Jan"}, "text": "Peak", "colr": "red"}],
        });
        let found = check(Root::Block("chart"), &mut chart);
        let mut paths: Vec<_> = codes(&found);
        paths.sort_unstable();
        assert_eq!(
            paths,
            [
                ("block.unknown-key", "chart._renderHeight"),
                ("block.unknown-key", "chart.annotations[0].colr"),
                ("block.unknown-key", "chart.axes.y.formt"),
                ("block.unknown-key", "chart.encoding.colour"),
                ("block.unknown-key", "chart.titel"),
            ]
        );
        let message = |path: &str| {
            found
                .iter()
                .find(|d| d.path == path)
                .map(|d| d.message.clone())
                .unwrap()
        };
        assert!(message("chart.titel").contains("Did you mean 'title'?"));
        assert!(message("chart.encoding.colour").contains("'color'"));
        assert!(message("chart.axes.y.formt").contains("'format'"));
        assert!(!message("chart._renderHeight").contains("Did you mean"));
        assert!(found.iter().all(|d| d.level == "warning"));
        // Dropped before anything renders them; the author's own row and anchor names stay.
        assert!(chart.get("titel").is_none() && chart.get("_renderHeight").is_none());
        assert!(chart["encoding"].get("colour").is_none());
        assert!(chart["axes"]["y"].get("formt").is_none());
        assert!(chart["annotations"][0].get("colr").is_none());
        assert_eq!(chart["annotations"][0]["at"], json!({"m": "Jan"}));
        assert_eq!(chart["data"]["inline"][0], json!({"m": "Jan", "v": 1}));
    }

    #[test]
    fn wrong_types_and_words_are_schema_errors_that_say_what_fits() {
        let mut chart = json!({
            "type": "donut", "title": 2024, "data": {"inline": []},
            "encoding": {"x": "m", "y": ["v"]}, "style": {"ratio": "wide"},
        });
        let found = check(Root::Block("chart"), &mut chart);
        let paths: Vec<_> = found
            .iter()
            .map(|d| (d.code.as_str(), d.path.as_str()))
            .collect();
        for path in [
            "chart.type",
            "chart.title",
            "chart.encoding.y",
            "chart.style.ratio",
        ] {
            assert!(paths.contains(&("block.schema", path)), "{path}: {paths:?}");
        }
        let kind = found.iter().find(|d| d.path == "chart.type").unwrap();
        assert!(
            kind.message.contains("'donut'") && kind.message.contains("not a known chart type"),
            "{}",
            kind.message
        );
        assert!(kind.expected.as_deref().unwrap().contains("'interval'"));
        assert!(found.iter().all(|d| d.level == "error"));
        // Every schema error carries what fits and a one-sentence fix (TYP-53).
        assert!(
            found
                .iter()
                .all(|d| d.expected.is_some() && d.fix.is_some())
        );
        assert!(
            kind.fix
                .as_deref()
                .unwrap()
                .starts_with("Set `chart.type` to")
        );
    }

    #[test]
    fn a_missing_required_field_is_a_schema_error() {
        let mut metric = json!({"label": "Revenue"});
        let found = check(Root::Block("metric"), &mut metric);
        assert_eq!(codes(&found), [("block.schema", "metric.value")]);
    }

    #[test]
    fn a_blank_required_title_is_a_schema_error_but_a_blank_alt_is_decorative() {
        for (tag, mut block) in [
            ("video", json!({"src": "a.mp4", "title": "  "})),
            ("audio", json!({"src": "a.mp3", "title": ""})),
        ] {
            let found = check(Root::Block(tag), &mut block);
            assert_eq!(codes(&found), [("block.schema", &*format!("{tag}.title"))]);
            assert!(found[0].message.contains("must not be empty"));
        }
        let mut image = json!({"src": "a.png", "alt": ""});
        assert!(check(Root::Block("image"), &mut image).is_empty());
    }

    #[test]
    fn unknown_frontmatter_keys_warn_and_stay() {
        let mut front = json!({"title": "Q3", "autor": "Daniel", "_internal": 1});
        let found = check(Root::Frontmatter, &mut front);
        assert_eq!(found.len(), 2);
        assert!(found.iter().all(|d| d.code == "frontmatter.unknown-key"));
        assert!(found[0].message.contains("'author'") || found[1].message.contains("'author'"));
        assert_eq!(
            front["autor"], "Daniel",
            "frontmatter keeps unknown keys in its metadata"
        );
    }
}
