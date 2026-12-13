use workbench_core::Size;

#[test]
fn fractional_percentages_survive_display_and_reparse() {
    for text in [
        "0.25%", "0.5%", "1%", "25.5%", "33.33%", "55%", "99.99%", "100%",
    ] {
        let original = text.parse::<Size>().unwrap();
        let saved = original.to_string();
        let restored = saved.parse::<Size>().unwrap();
        assert_eq!(original, restored, "round-trip for {text} produced {saved}");
        assert_eq!(saved, text);
    }
    assert_eq!("300px".parse::<Size>().unwrap().to_string(), "300px");
}

#[test]
fn a_saved_recipe_preserves_fractional_sizes_and_rejects_invalid_values() {
    let source = include_str!("../../../examples/web-development.toml").replace("50%", "0.25%");
    let mut config = workbench_core::parse_config(&source, "memory").unwrap();
    let text = toml::to_string_pretty(&config).unwrap();
    assert!(text.contains("0.25%"));
    assert_eq!(
        config,
        workbench_core::parse_config(&text, "memory").unwrap()
    );
    for invalid in [Size::Percent(f64::NAN), Size::Percent(1.5), Size::Pixels(0)] {
        config.workbench.get_mut("web-dev").unwrap().windows[0]
            .layout
            .column_width = Some(invalid);
        assert!(toml::to_string_pretty(&config).is_err());
    }
    assert!("5e-324%".parse::<Size>().is_err());
}
