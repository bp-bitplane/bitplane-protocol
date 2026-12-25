//! Effect Schema decoders, generated from the protocol's JSON Schema: one exported
//! schema and type per `$defs` entry, decoding missing fields and open enums as Rust does.

use std::collections::BTreeSet;
use std::fmt::Write;

use serde_json::{Map, Value};

const HEADER: &str = r#"// Generated from the bitplane-protocol crate. Do not edit.
import { Effect, Schema, SchemaTransformation } from "effect";

/** A field that decodes to `value` when its key is missing. */
function withDefault<S extends Schema.Constraint>(schema: S, value: S["Encoded"]) {
  return Schema.withDecodingDefaultKey<S>(Effect.succeed(value))(schema);
}

/** A string enum that decodes a value it does not know as `fallback`. */
function openLiterals<const L extends ReadonlyArray<string>>(fallback: L[number], literals: L) {
  return Schema.String.pipe(
    Schema.decodeTo(
      Schema.Literals(literals),
      SchemaTransformation.transform<L[number], string>({
        decode: (value) =>
          ((literals as ReadonlyArray<string>).includes(value) ? value : fallback) as L[number],
        encode: (value) => value,
      }),
    ),
  );
}

/**
 * A union of structs tagged by `tag` that decodes a missing tag, or one no
 * member has, as `{ [tag]: fallback }`; a known tag with bad fields still fails.
 */
function openTagged<const Members extends ReadonlyArray<Schema.Struct<Schema.Struct.Fields>>>(
  tag: string,
  fallback: string,
  members: Members,
) {
  const union = Schema.Union(members);
  const tags = members.map((member) => (member.fields[tag] as Schema.Literal<string>).literal);
  return Schema.Unknown.pipe(
    Schema.decodeTo(
      union,
      SchemaTransformation.transform<(typeof union)["Encoded"], unknown>({
        decode: (input) =>
          (isTagged(input, tag, tags) ? input : { [tag]: fallback }) as (typeof union)["Encoded"],
        encode: (value) => value,
      }),
    ),
  );
}

/**
 * An externally tagged union, of string literals and one-key structs, that
 * decodes anything else as `fallback`.
 */
function openExternal<const Members extends ReadonlyArray<Schema.Constraint>>(
  fallback: string,
  members: Members,
) {
  const union = Schema.Union(members);
  const units = members.flatMap((member) =>
    "literals" in member
      ? (member.literals as ReadonlyArray<string>)
      : "literal" in member
        ? [member.literal as string]
        : [],
  );
  const keys = members.flatMap((member) =>
    "fields" in member ? Object.keys(member.fields as Schema.Struct.Fields) : [],
  );
  return Schema.Unknown.pipe(
    Schema.decodeTo(
      union,
      SchemaTransformation.transform<(typeof union)["Encoded"], unknown>({
        decode: (input) =>
          (isExternallyTagged(input, units, keys) ? input : fallback) as (typeof union)["Encoded"],
        encode: (value) => value,
      }),
    ),
  );
}

function isExternallyTagged(
  input: unknown,
  units: ReadonlyArray<string>,
  keys: ReadonlyArray<string>,
): boolean {
  if (typeof input === "string") return units.includes(input);
  if (typeof input !== "object" || input === null || Array.isArray(input)) return false;
  const present = Object.keys(input);
  return present.length === 1 && keys.includes(present[0] as string);
}

function isTagged(input: unknown, tag: string, tags: ReadonlyArray<string>): boolean {
  if (typeof input !== "object" || input === null || Array.isArray(input)) return false;
  const value = (input as Record<string, unknown>)[tag];
  return typeof value === "string" && tags.includes(value);
}
"#;

const CHECK_HEADER: &str = r#"// Generated from the bitplane-protocol crate. Do not edit.
// Each schema in schema.ts accepts every value generated.ts types as read off
// the wire, and decodes to exactly that type, up to readonly and defaulted keys.
import type * as Wire from "./generated.ts";
import type * as Schemas from "./schema.ts";

/** `T` with every key required, readonly and defined, and keys that can't hold a value dropped. */
type Normal<T> =
  T extends ReadonlyArray<infer U>
    ? ReadonlyArray<Normal<U>>
    : T extends object
      ? {
          readonly [K in keyof T as [Exclude<T[K], undefined>] extends [never]
            ? never
            : K]-?: Normal<Exclude<T[K], undefined>>;
        }
      : T;
type Same<A, B> =
  (<X>() => X extends Normal<A> ? 1 : 2) extends <X>() => X extends Normal<B> ? 1 : 2
    ? true
    : false;
type Fits<S extends { readonly Type: unknown; readonly Encoded: unknown }, Wire> = [Wire] extends [
  S["Encoded"],
]
  ? Same<S["Type"], Wire>
  : false;
type Expect<T extends true> = T;

export type Checks = [
"#;

/// The TS module of Effect schemas for every definition in `schema`.
pub fn effect_schema(schema: &Value) -> String {
    let defs = definitions(schema);
    let mut out = String::from(HEADER);
    for name in dependency_order(defs) {
        let def = &defs[name];
        out.push('\n');
        doc(&mut out, def, "");
        let _ = writeln!(out, "export const {name} = {};", emit(def, 0));
        let _ = writeln!(out, "export type {name} = typeof {name}.Type;");
    }
    out
}

/// A type-only TS module that fails to compile when a schema's type differs
/// from the type `typescript` generates for reading the same definition.
pub fn effect_schema_check(schema: &Value, typescript: &str) -> String {
    let mut out = String::from(CHECK_HEADER);
    for name in definitions(schema).keys() {
        let wire = [format!("{name}_Deserialize"), name.clone()]
            .into_iter()
            .find(|wire| typescript.contains(&format!("export type {wire} =")));
        if let Some(wire) = wire {
            let _ = writeln!(out, "  Expect<Fits<typeof Schemas.{name}, Wire.{wire}>>,");
        }
    }
    out.push_str("];\n");
    out
}

fn definitions(schema: &Value) -> &Map<String, Value> {
    schema["$defs"]
        .as_object()
        .expect("the JSON Schema has $defs")
}

/// Every definition after the ones it refers to, so no schema needs `suspend`.
fn dependency_order(defs: &Map<String, Value>) -> Vec<&String> {
    fn visit<'a>(
        name: &'a String,
        defs: &'a Map<String, Value>,
        done: &mut BTreeSet<&'a str>,
        path: &mut Vec<&'a str>,
        order: &mut Vec<&'a String>,
    ) {
        if done.contains(name.as_str()) {
            return;
        }
        assert!(
            !path.contains(&name.as_str()),
            "recursive definition {path:?} -> {name}: emit it with Schema.suspend"
        );
        path.push(name);
        let mut refs = BTreeSet::new();
        collect_refs(&defs[name], &mut refs);
        for target in refs {
            let (key, _) = defs
                .get_key_value(target.as_str())
                .unwrap_or_else(|| panic!("{name} refers to missing definition {target}"));
            visit(key, defs, done, path, order);
        }
        path.pop();
        done.insert(name);
        order.push(name);
    }
    let mut done = BTreeSet::new();
    let mut order = Vec::new();
    for name in defs.keys() {
        visit(name, defs, &mut done, &mut Vec::new(), &mut order);
    }
    order
}

fn collect_refs(node: &Value, refs: &mut BTreeSet<String>) {
    match node {
        Value::Object(map) => {
            for (key, value) in map {
                match (key.as_str(), value) {
                    ("$ref", Value::String(target)) => {
                        refs.insert(ref_name(target).to_owned());
                    }
                    ("description" | "const" | "enum" | "default", _) => {}
                    _ => collect_refs(value, refs),
                }
            }
        }
        Value::Array(items) => items.iter().for_each(|item| collect_refs(item, refs)),
        _ => {}
    }
}

fn ref_name(target: &str) -> &str {
    target
        .strip_prefix("#/$defs/")
        .unwrap_or_else(|| panic!("unsupported $ref {target}"))
}

fn emit(node: &Value, depth: usize) -> String {
    let map = match node {
        Value::Bool(true) => return "Schema.Unknown".into(),
        Value::Object(map) => map,
        other => panic!("unsupported schema {other}"),
    };
    if let Some(Value::String(target)) = map.get("$ref") {
        return ref_name(target).into();
    }
    if let Some(Value::Array(members)) = map.get("anyOf") {
        return emit_union(members, depth);
    }
    if let Some(Value::Array(members)) = map.get("oneOf") {
        return emit_one_of(map, members, depth);
    }
    if let Some(value) = map.get("const") {
        return format!("Schema.Literal({value})");
    }
    if let Some(Value::Array(values)) = map.get("enum") {
        let values: Option<Vec<String>> = values
            .iter()
            .map(|v| v.as_str().map(str::to_owned))
            .collect();
        let values = values.expect("enum values are strings");
        if map.contains_key("x-closed") {
            return closed_literals(&values);
        }
        return literals(values);
    }
    match map.get("type") {
        Some(Value::Array(types)) => {
            let others: Vec<&Value> = types.iter().filter(|kind| *kind != "null").collect();
            assert!(
                others.len() == 1 && others.len() < types.len(),
                "unsupported type list {types:?}"
            );
            let mut inner = map.clone();
            inner.insert("type".into(), others[0].clone());
            format!("Schema.NullOr({})", emit(&Value::Object(inner), depth))
        }
        Some(Value::String(kind)) => match kind.as_str() {
            "string" => "Schema.String".into(),
            "boolean" => "Schema.Boolean".into(),
            "null" => "Schema.Null".into(),
            "number" => "Schema.Number".into(),
            "integer" => emit_integer(map),
            "array" => format!("Schema.Array({})", emit(&map["items"], depth)),
            "object" => emit_object(map, depth),
            other => panic!("unsupported type {other}"),
        },
        // Annotations alone, such as only a `description`, accept anything.
        None if map
            .keys()
            .all(|key| key == "description" || key == "default") =>
        {
            "Schema.Unknown".into()
        }
        _ => panic!("unsupported schema {}", Value::Object(map.clone())),
    }
}

fn emit_integer(map: &Map<String, Value>) -> String {
    let mut checks = Vec::new();
    if let Some(minimum) = map.get("minimum") {
        checks.push(format!("Schema.isGreaterThanOrEqualTo({minimum})"));
    }
    if let Some(maximum) = map.get("maximum") {
        checks.push(format!("Schema.isLessThanOrEqualTo({maximum})"));
    }
    if checks.is_empty() {
        "Schema.Int".into()
    } else {
        format!("Schema.Int.check({})", checks.join(", "))
    }
}

fn emit_object(map: &Map<String, Value>, depth: usize) -> String {
    if let Some(Value::Object(properties)) = map.get("properties") {
        assert!(
            !matches!(map.get("additionalProperties"), Some(Value::Object(_))),
            "objects with both properties and additionalProperties are unsupported"
        );
        return emit_struct(map, properties, depth);
    }
    match map.get("additionalProperties") {
        Some(value @ Value::Object(_)) => {
            format!("Schema.Record(Schema.String, {})", emit(value, depth))
        }
        _ => "Schema.Struct({})".into(),
    }
}

fn emit_struct(map: &Map<String, Value>, properties: &Map<String, Value>, depth: usize) -> String {
    let required: BTreeSet<&str> = map
        .get("required")
        .and_then(Value::as_array)
        .map(|names| names.iter().filter_map(Value::as_str).collect())
        .unwrap_or_default();
    let indent = "  ".repeat(depth + 1);
    let mut out = String::from("Schema.Struct({\n");
    for (key, value) in properties {
        doc(&mut out, value, &indent);
        let schema = emit(value, depth + 1);
        let schema = if required.contains(key.as_str()) {
            schema
        } else if let Some(default) = value.get("default") {
            format!("withDefault({schema}, {default})")
        } else if schema.starts_with("Schema.NullOr(") || schema == "Schema.Unknown" {
            format!("withDefault({schema}, null)")
        } else if let Some(default) = type_default(value) {
            format!("withDefault({schema}, {default})")
        } else {
            format!("Schema.optionalKey({schema})")
        };
        let _ = writeln!(out, "{indent}{}: {schema},", property_key(key));
    }
    let _ = write!(out, "{}}})", "  ".repeat(depth));
    out
}

/// Rust's `Default` for a field of this JSON type.
fn type_default(node: &Value) -> Option<&'static str> {
    match node.get("type")?.as_str()? {
        "boolean" => Some("false"),
        "integer" | "number" => Some("0"),
        "string" => Some("\"\""),
        "array" => Some("[]"),
        _ => None,
    }
}

fn emit_union(members: &[Value], depth: usize) -> String {
    let others: Vec<&Value> = members.iter().filter(|member| !is_null(member)).collect();
    if others.len() == 1 && members.len() == 2 {
        return format!("Schema.NullOr({})", emit(others[0], depth));
    }
    list(
        "Schema.Union",
        members.iter().map(|m| emit(m, depth + 1)),
        depth,
    )
}

/// `oneOf` is a string enum, a tagged union, or, with `properties` beside it,
/// fields every alternative shares.
fn emit_one_of(map: &Map<String, Value>, members: &[Value], depth: usize) -> String {
    let members: Vec<Value> = members.iter().map(|m| with_shared_fields(map, m)).collect();
    if let Some(values) = string_constants(&members) {
        return literals(values);
    }
    let emitted = members.iter().map(|m| emit(m, depth + 2));
    if let Some((tag, fallback)) = open_tag(&members) {
        let indent = "  ".repeat(depth + 1);
        let members = array(emitted, depth + 1);
        return format!(
            "openTagged(\n{indent}{}, {},\n{indent}{members},\n{})",
            quote(&tag),
            quote(&fallback),
            "  ".repeat(depth)
        );
    }
    if let Some(fallback) = open_external(&members) {
        let indent = "  ".repeat(depth + 1);
        let members = array(
            members.iter().map(|m| emit(&closed(m), depth + 2)),
            depth + 1,
        );
        return format!(
            "openExternal(\n{indent}{},\n{indent}{members},\n{})",
            quote(&fallback),
            "  ".repeat(depth)
        );
    }
    list(
        "Schema.Union",
        members.iter().map(|m| emit(m, depth + 1)),
        depth,
    )
}

/// The fallback unit of an externally tagged enum with an `unknown` unit.
fn open_external(members: &[Value]) -> Option<String> {
    let mut units = Vec::new();
    for member in members {
        if let Some(values) = string_constants(std::slice::from_ref(member)) {
            units.extend(values);
            continue;
        }
        let required = member.get("required")?.as_array()?;
        let [Value::String(_)] = required.as_slice() else {
            return None;
        };
    }
    units.into_iter().find(|u| is_unknown(u))
}

/// A string-enum member with its fallback taken as a plain literal, since
/// the enclosing schema maps values it does not know.
fn closed(member: &Value) -> Value {
    match string_constants(std::slice::from_ref(member)) {
        Some(values) => serde_json::json!({ "type": "string", "enum": values, "x-closed": true }),
        None => member.clone(),
    }
}

fn with_shared_fields(map: &Map<String, Value>, member: &Value) -> Value {
    let Some(Value::Object(shared)) = map.get("properties") else {
        return member.clone();
    };
    let mut member = member
        .as_object()
        .expect("oneOf member is an object")
        .clone();
    let properties = member
        .entry("properties")
        .or_insert_with(|| Value::Object(Map::new()))
        .as_object_mut()
        .expect("properties is an object");
    for (key, value) in shared {
        properties.insert(key.clone(), value.clone());
    }
    let mut required: Vec<Value> = member
        .get("required")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    for name in map
        .get("required")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
    {
        if !required.contains(name) {
            required.push(name.clone());
        }
    }
    member.insert("required".into(), Value::Array(required));
    member.insert("type".into(), "object".into());
    Value::Object(member)
}

/// The values, when every member is a string constant.
fn string_constants(members: &[Value]) -> Option<Vec<String>> {
    let mut values = Vec::new();
    for member in members {
        match (member.get("const"), member.get("enum")) {
            (Some(Value::String(value)), _) => values.push(value.clone()),
            (None, Some(Value::Array(items))) if items.iter().all(Value::is_string) => {
                values.extend(items.iter().filter_map(Value::as_str).map(str::to_owned));
            }
            _ => return None,
        }
    }
    Some(values)
}

/// The tag and its fallback value, when every member is an object with a
/// required constant tag and one of them is `unknown`.
fn open_tag(members: &[Value]) -> Option<(String, String)> {
    let first = members.first()?.get("properties")?.as_object()?;
    first.keys().find_map(|tag| {
        let tags: Option<Vec<String>> = members
            .iter()
            .map(|member| {
                let required = member.get("required")?.as_array()?;
                if !required.iter().any(|name| name == tag.as_str()) {
                    return None;
                }
                let value = member.get("properties")?.get(tag)?.get("const")?;
                value.as_str().map(str::to_owned)
            })
            .collect();
        let fallback = tags?.into_iter().find(|t| is_unknown(t))?;
        Some((tag.clone(), fallback))
    })
}

fn literals(values: Vec<String>) -> String {
    match values.iter().find(|v| is_unknown(v)) {
        Some(fallback) => format!("openLiterals({}, [{}])", quote(fallback), quoted(&values)),
        None => closed_literals(&values),
    }
}

fn closed_literals(values: &[String]) -> String {
    let quoted = quoted(values);
    match values {
        [_] => format!("Schema.Literal({quoted})"),
        _ => format!("Schema.Literals([{quoted}])"),
    }
}

fn is_unknown(value: &str) -> bool {
    value.eq_ignore_ascii_case("unknown")
}

fn quoted(values: &[String]) -> String {
    values
        .iter()
        .map(|v| quote(v))
        .collect::<Vec<_>>()
        .join(", ")
}

fn quote(value: &str) -> String {
    Value::from(value).to_string()
}

fn list(callee: &str, items: impl Iterator<Item = String>, depth: usize) -> String {
    format!("{callee}({})", array(items, depth))
}

fn array(items: impl Iterator<Item = String>, depth: usize) -> String {
    let indent = "  ".repeat(depth + 1);
    let mut out = String::from("[\n");
    for item in items {
        let _ = writeln!(out, "{indent}{item},");
    }
    let _ = write!(out, "{}]", "  ".repeat(depth));
    out
}

fn is_null(node: &Value) -> bool {
    node.get("type").and_then(Value::as_str) == Some("null")
}

fn property_key(key: &str) -> String {
    let identifier = key
        .chars()
        .next()
        .is_some_and(|c| c.is_ascii_alphabetic() || c == '_')
        && key.chars().all(|c| c.is_ascii_alphanumeric() || c == '_');
    if identifier {
        key.into()
    } else {
        Value::from(key).to_string()
    }
}

fn doc(out: &mut String, node: &Value, indent: &str) {
    let Some(description) = node.get("description").and_then(Value::as_str) else {
        return;
    };
    let description = description.replace("*/", "*\\/");
    let lines: Vec<&str> = description.lines().collect();
    if let [line] = lines.as_slice() {
        let _ = writeln!(out, "{indent}/** {line} */");
        return;
    }
    let _ = writeln!(out, "{indent}/**");
    for line in lines {
        let _ = writeln!(out, "{}", format!("{indent} * {line}").trim_end());
    }
    let _ = writeln!(out, "{indent} */");
}
