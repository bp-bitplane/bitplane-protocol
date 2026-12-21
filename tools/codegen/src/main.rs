//! Rewrites the committed TS types, JSON Schema and method manifest from the
//! protocol crate.

use codegen::{
    JSON_SCHEMA_PATH, METHODS_PATH, TYPESCRIPT_PATH, json_schema, methods, repo_root, typescript,
};

fn main() -> std::io::Result<()> {
    let root = repo_root();
    std::fs::write(root.join(TYPESCRIPT_PATH), typescript())?;
    std::fs::write(root.join(JSON_SCHEMA_PATH), json_schema())?;
    std::fs::write(root.join(METHODS_PATH), methods())?;
    Ok(())
}
