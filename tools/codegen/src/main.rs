//! Rewrites the committed TS types, JSON Schema, Effect schemas and method
//! manifest from the protocol crate.

use codegen::{
    EFFECT_SCHEMA_CHECK_PATH, EFFECT_SCHEMA_PATH, JSON_SCHEMA_PATH, METHODS_PATH, TYPESCRIPT_PATH,
    effect_schema, effect_schema_check, json_schema, methods, repo_root, typescript,
};

fn main() -> std::io::Result<()> {
    let root = repo_root();
    std::fs::write(root.join(TYPESCRIPT_PATH), typescript())?;
    std::fs::write(root.join(JSON_SCHEMA_PATH), json_schema())?;
    std::fs::write(root.join(METHODS_PATH), methods())?;
    std::fs::write(root.join(EFFECT_SCHEMA_PATH), effect_schema())?;
    std::fs::write(root.join(EFFECT_SCHEMA_CHECK_PATH), effect_schema_check())?;
    Ok(())
}
