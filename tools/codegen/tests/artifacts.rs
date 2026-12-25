//! The committed TS types, JSON Schema, Effect schemas and method manifest
//! must match the Rust types.

use codegen::{
    EFFECT_SCHEMA_CHECK_PATH, EFFECT_SCHEMA_PATH, JSON_SCHEMA_PATH, METHODS_PATH, TYPESCRIPT_PATH,
    effect_schema, effect_schema_check, json_schema, methods, repo_root, typescript,
};

#[test]
fn committed_typescript_is_current() {
    check(TYPESCRIPT_PATH, &typescript());
}

#[test]
fn committed_json_schema_is_current() {
    check(JSON_SCHEMA_PATH, &json_schema());
}

#[test]
fn committed_effect_schema_is_current() {
    check(EFFECT_SCHEMA_PATH, &effect_schema());
    check(EFFECT_SCHEMA_CHECK_PATH, &effect_schema_check());
}

#[test]
fn committed_methods_are_current() {
    check(METHODS_PATH, &methods());
}

fn check(relative: &str, fresh: &str) {
    let committed = std::fs::read_to_string(repo_root().join(relative)).unwrap_or_default();
    assert!(
        fresh == committed,
        "{relative} is stale: run `cargo run -p codegen`"
    );
}
