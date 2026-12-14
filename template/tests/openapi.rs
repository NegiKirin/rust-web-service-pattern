use serde_json::Value;
use std::process::Command;

#[test]
fn exported_spec_matches_the_business_api() {
    let path = std::env::temp_dir().join(format!("openapi-{}.json", uuid::Uuid::new_v4()));
    let output = Command::new(env!("CARGO_BIN_EXE_http-example-server"))
        .arg("--export-openapi")
        .arg(&path)
        .output()
        .unwrap();
    assert!(output.status.success(), "{:?}", output);
    let bytes = std::fs::read(&path).unwrap();
    std::fs::remove_file(path).unwrap();
    let spec: Value = serde_json::from_slice(&bytes).unwrap();

    let paths = spec["paths"].as_object().unwrap();
    assert_eq!(paths.len(), 3);
    for (path, methods) in [
        ("/api/v1/users", &["get", "post"][..]),
        ("/api/v1/users/{id}", &["get", "put", "delete"][..]),
        ("/api/v1/users/{id}/profile", &["get"][..]),
    ] {
        let item = paths[path].as_object().unwrap();
        assert_eq!(item.len(), methods.len());
        for method in methods {
            assert!(item[*method]["operationId"].is_string());
        }
    }
    let create = &paths["/api/v1/users"]["post"]["responses"];
    assert!(create["201"]["headers"]["Location"].is_object());
    assert!(create["400"]["content"]["application/json"].is_object());
    assert!(create["400"]["content"]["text/plain"].is_object());
    assert!(paths["/api/v1/users/{id}"]["delete"]["responses"]["204"]
        .get("content")
        .is_none());
    let id = &paths["/api/v1/users/{id}"]["get"]["parameters"][0];
    assert_eq!(id["required"], true);
    assert_eq!(id["schema"]["format"], "uuid");
    assert_references_resolve(&spec, &spec);
}

fn assert_references_resolve(node: &Value, spec: &Value) {
    match node {
        Value::Object(fields) => {
            if let Some(reference) = fields.get("$ref").and_then(Value::as_str) {
                let pointer = reference.strip_prefix('#').unwrap();
                assert!(spec.pointer(pointer).is_some(), "Missing {reference}");
            }
            for child in fields.values() {
                assert_references_resolve(child, spec);
            }
        }
        Value::Array(children) => {
            for child in children {
                assert_references_resolve(child, spec);
            }
        }
        _ => {}
    }
}
