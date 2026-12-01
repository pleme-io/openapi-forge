fn manifest() -> toml::Table {
    let text = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/Cargo.toml"))
        .expect("read Cargo.toml");
    text.parse().expect("parse Cargo.toml")
}

fn floor(req: &str) -> (u64, u64, u64) {
    let mut parts = req
        .trim_start_matches(['^', '=', '~', ' '])
        .split('.')
        .map(|p| p.parse::<u64>().expect("numeric version part"));
    (
        parts.next().unwrap_or(0),
        parts.next().unwrap_or(0),
        parts.next().unwrap_or(0),
    )
}

fn requirement(deps: &toml::Table, key: &str) -> String {
    match &deps[key] {
        toml::Value::String(s) => s.clone(),
        toml::Value::Table(t) => t["version"].as_str().expect("version").to_owned(),
        other => panic!("unexpected requirement for {key}: {other:?}"),
    }
}

#[test]
fn every_admitted_takumi_shares_our_sekkei() {
    let m = manifest();
    let deps = m["dependencies"].as_table().expect("dependencies");
    assert_eq!(floor(&requirement(deps, "sekkei")).0, 0);
    assert_eq!(floor(&requirement(deps, "sekkei")).1, 2);
    assert!(
        floor(&requirement(deps, "takumi")) >= (0, 1, 6),
        "pleme-io-takumi below 0.1.6 links sekkei 0.1, a second Schema type"
    );
}

#[test]
fn our_schema_is_the_schema_takumi_resolves() {
    let schema: openapi_forge::SchemaObject =
        serde_json::from_value(serde_json::json!({ "type": "string" })).expect("schema");
    assert_eq!(
        takumi::schema_to_field_type(&schema),
        openapi_forge::TypeInfo::String
    );
}
