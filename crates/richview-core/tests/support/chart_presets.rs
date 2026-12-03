use super::*;

fn base(name: &str) -> (String, Option<Value>) {
    if let Some(recipe) = recipe_layer(name) {
        (
            recipe["preset"].as_str().unwrap().to_owned(),
            Some(recipe.clone()),
        )
    } else {
        (name.to_owned(), None)
    }
}

fn merged(name: &str, recipe: Option<&Value>) -> Value {
    let mut doc = json!({});
    merge_layer(&mut doc, builtin_document(name).expect("preset"));
    if let Some(recipe) = recipe {
        merge_layer(&mut doc, recipe);
    }
    let mut chart = json!({});
    for section in ["tokens", "chart", "motion", "settings", "components"] {
        if let Some(value) = doc.get(section) {
            chart[section] = value.clone();
        }
    }
    chart
}

#[test]
fn bundled_chart_presets_match_the_style_cascade() {
    let mut catalog = serde_json::Map::new();
    for name in presets::preset_names() {
        let (base, recipe) = base(name);
        let screen = merged(&base, recipe.as_ref());
        let dark_recipe = screen
            .pointer("/settings/colors/background")
            .and_then(Value::as_str)
            .and_then(richview_chart::color::parse)
            .is_some_and(brand::is_dark);
        let counterpart = print_counterpart(&base);
        let mut entry = json!({"screen": screen});
        if counterpart.is_some() || dark_recipe {
            entry["print"] = merged(counterpart.unwrap_or(&base), recipe.as_ref());
        }
        catalog.insert(name.to_owned(), entry);
    }
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../richview-chart-spec/src/presets.json");
    let text = serde_json::to_string_pretty(&catalog).unwrap() + "\n";
    if std::env::var_os("RICHVIEW_BLESS").is_some() {
        std::fs::write(path, text).unwrap();
    } else {
        assert_eq!(
            std::fs::read_to_string(path).unwrap(),
            text,
            "run with RICHVIEW_BLESS=1"
        );
    }
}

#[test]
fn each_package_preset_matches_the_report_theme_except_plot_text_size() {
    let catalog: Value = serde_json::from_str(include_str!(
        "../../../richview-chart-spec/src/presets.json"
    ))
    .unwrap();
    for name in catalog.as_object().unwrap().keys() {
        let package = richview_chart_spec::theme(&json!(name));
        assert!(
            !richview_chart_spec::has_errors(&package.diagnostics),
            "{name}: {:?}",
            package.diagnostics
        );
        let mut diagnostics = Vec::new();
        let report = resolve_styles(std::slice::from_ref(name), &mut diagnostics);
        assert!(
            !richview_chart_spec::has_errors(&diagnostics),
            "{name}: {diagnostics:?}"
        );
        let report_theme = crate::figure::chart_theme(&report);
        let default_size = richview_chart::layout::ChartTheme::default().size;
        let factor = match name.as_str() {
            "ledger" => 0.9,
            "signal" => 1.1,
            _ => 1.0,
        };
        assert_eq!(report_theme.size, default_size, "{name}");
        assert_eq!(package.screen.size, default_size * factor, "{name}");
        let mut package_theme = package.screen;
        package_theme.size = report_theme.size;
        assert_eq!(package_theme, report_theme, "{name}");
    }
}

#[test]
fn explicit_report_text_size_preserves_plot_text_size() {
    let default_size = richview_chart::layout::ChartTheme::default().size;
    for step in settings::STEPS {
        let mut diagnostics = Vec::new();
        let report = resolve_styles(&[format!("text-size: {step}\n")], &mut diagnostics);
        assert!(diagnostics.is_empty(), "{step}: {diagnostics:?}");
        assert_eq!(
            crate::figure::chart_theme(&report).size,
            default_size,
            "{step}"
        );
    }
}
