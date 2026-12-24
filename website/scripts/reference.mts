// Renders the Reference section from schema/methods.json, schema/protocol.schema.json,
// test-vectors/messages and GLOSSARY.md into generated/reference.

import { mkdirSync, readdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";

// biome-ignore lint/suspicious/noExplicitAny: JSON Schema documents are walked structurally.
type Schema = { [key: string]: any };

type MethodEntry = {
  name: string;
  doc: string;
  direction: "request" | "notification" | "event";
  endpoint: "daemon" | "gateway";
  errors: string[];
  params: Schema | null;
  result: Schema | null;
};

type Example = {
  title: string;
  request?: Schema;
  response?: Schema;
  event?: Schema;
  notification?: Schema;
};

type Group = {
  module: string;
  dir: string;
  slug: string;
  title: string;
  summary: string;
  owns: (method: string) => boolean;
  parts?: Part[];
};

type Part = { title: string; owns: (method: string) => boolean };

type Category = { dir: string; label: string; position: number };

// Daemon modules follow the capabilities in `hello`; root methods are always available.
const CATEGORIES: Category[] = [
  { dir: "daemon", label: "Daemon modules", position: 2 },
  { dir: "gateway", label: "Gateway modules", position: 3 },
];

const MODULE_TITLES: Record<string, string> = {
  root: "root: always available",
  gateway: "gateway",
};

const repo = join(import.meta.dirname, "..", "..");
const out = join(import.meta.dirname, "..", "generated", "reference");

const ROOT_PARTS: Part[] = [
  { title: "Connection", owns: (m) => m === "hello" || m.startsWith("daemon.") },
  { title: "`job.*`", owns: ns("job") },
  { title: "`settings.*`", owns: ns("settings") },
];

const GROUPS: Group[] = [
  {
    module: "root",
    dir: "daemon",
    slug: "root",
    title: "root",
    summary: "The methods every daemon serves, whatever its capabilities.",
    owns: (m) => ROOT_PARTS.some((part) => part.owns(m)),
    parts: ROOT_PARTS,
  },
  group(
    "session",
    "daemon",
    "session",
    "session",
    "Sessions and attachments to them.",
    ns("session"),
  ),
  group(
    "agent",
    "daemon",
    "agent",
    "agent",
    "Coding agents running in agent terminals.",
    ns("agent"),
  ),
  group("fs", "daemon", "fs", "fs", "Listing, reading and watching paths on the host.", ns("fs")),
  group("git", "daemon", "git", "git", "Repo status, blobs, and watching repos.", ns("git")),
  group(
    "plane",
    "daemon",
    "plane",
    "plane",
    "Planes, drafts and projects, through `bp`.",
    ns("plane"),
  ),
  group(
    "gateway",
    "gateway",
    "methods",
    "gateway",
    "The gateway connection (`/ws`): its handshake and the host list.",
    ns("gateway"),
  ),
];

const JSONRPC_ERRORS: [number, string, string][] = [
  [-32700, "Parse error", "The message was not valid JSON. The response's `id` is `null`."],
  [-32600, "Invalid request", "Not a valid request, or not valid in the current state."],
  [-32601, "Method not found", "No such method on this endpoint."],
  [-32602, "Invalid params", "The params do not decode as the method's params type."],
  [-32603, "Internal error", "The server failed; the message names the cause."],
  [-32000, "Server error", "A protocol error: `data.code` names it (see below)."],
];

const manifest = readJson<{
  protocolVersion: number;
  minProtocolVersion: number;
  methods: MethodEntry[];
}>(join(repo, "schema", "methods.json"));
const defs = readJson<{ $defs: Record<string, Schema> }>(
  join(repo, "schema", "protocol.schema.json"),
).$defs;
const methods: MethodEntry[] = manifest.methods;

rmSync(out, { recursive: true, force: true });
mkdirSync(out, { recursive: true });

const usedBy = typeUsage();
writeFileSync(join(out, "index.md"), indexPage());
for (const { dir, label, position } of CATEGORIES) {
  mkdirSync(join(out, dir), { recursive: true });
  writeFileSync(
    join(out, dir, "_category_.json"),
    `${JSON.stringify({ label, position, collapsed: false }, null, 2)}\n`,
  );
}
for (const dir of new Set(GROUPS.map((group) => group.dir))) {
  GROUPS.filter((group) => group.dir === dir).forEach((group, i) => {
    writeFileSync(join(out, dir, `${group.slug}.md`), groupPage(group, i + 1));
  });
}
writeFileSync(join(out, "gateway", "endpoints.md"), endpointsPage(0));
writeFileSync(join(out, "types.md"), typesPage());
writeFileSync(join(out, "errors.md"), errorsPage());
writeFileSync(join(out, "glossary.md"), glossaryPage());

function indexPage(): string {
  const lines = [
    frontMatter({ title: "Reference", sidebar_position: 1, slug: "/" }),
    "# Reference",
    "",
    `Protocol version **${manifest.protocolVersion}** (oldest supported: ${manifest.minProtocolVersion}).`,
    "Generated from the `bitplane-protocol` crate: `schema/methods.json`, `schema/protocol.schema.json`",
    "and `test-vectors/messages`. Every example on these pages is checked by the crate's tests.",
  ];
  for (const section of ["daemon", "gateway"]) {
    const label = CATEGORIES.find((c) => c.dir === section)?.label;
    lines.push("", `## ${label}`);
    if (section === "gateway") {
      lines.push(
        "",
        "Served at `/ws`. Each host's daemon is at `/ws/hosts/<id>`: see [Endpoints](/reference/gateway/endpoints).",
      );
    }
    const modules = [
      ...new Set(GROUPS.filter((g) => g.dir.startsWith(section)).map((g) => g.module)),
    ];
    for (const module of modules) {
      if (section === "daemon") lines.push("", `### ${MODULE_TITLES[module] ?? module}`);
      lines.push("", "| Method | Kind | Summary |", "| --- | --- | --- |");
      for (const group of GROUPS.filter((g) => g.module === module)) {
        for (const m of methods.filter((m) => group.owns(m.name))) {
          lines.push(
            `| [\`${m.name}\`](${methodLink(m.name)}) | ${m.direction} | ${cell(firstSentence(m.doc))} |`,
          );
        }
      }
    }
  }
  return `${lines.join("\n")}\n`;
}

function groupPage(group: Group, position: number): string {
  const own = methods.filter((m) => group.owns(m.name));
  const lines = [
    frontMatter({ title: group.title, sidebar_position: position }),
    `# ${group.parts ? group.title : `\`${group.title}.*\``}`,
    "",
    group.summary,
    "",
  ];
  if (!group.parts) {
    for (const m of own) lines.push(...methodSection(m, 2));
  }
  for (const part of group.parts ?? []) {
    lines.push(`## ${part.title}`, "");
    for (const m of own.filter((m) => part.owns(m.name))) lines.push(...methodSection(m, 3));
  }
  return `${lines.join("\n")}\n`;
}

// The gateway's WebSocket paths; docs/transport.md has the rules behind them.
function endpointsPage(position: number): string {
  return `${frontMatter({ title: "Endpoints", sidebar_position: position })}# Gateway endpoints

A gateway serves two WebSocket paths, by default at \`ws://127.0.0.1:7420\`. [Transport](/transport#gateway) has the rules behind them.

| Path | Carries | First message |
| --- | --- | --- |
| [\`/ws\`](#gateway-connection) | [\`gateway.*\`](/reference/gateway/methods) | [\`gateway.hello\`](${methodLink("gateway.hello")}) |
| [\`/ws/hosts/<id>\`](#host-connection) | The [daemon modules](/reference#daemon-modules) of host \`<id>\` | [\`hello\`](${methodLink("hello")}) |

## Connecting

\`\`\`mermaid
sequenceDiagram
  participant C as client
  participant G as gateway
  participant D as daemon
  C->>G: open /ws
  C->>G: gateway.hello
  G-->>C: result
  C->>G: gateway.hosts.watch
  G-->>C: result { hosts: [{ id, status, … }] }
  Note over C,D: for each host the client uses, e.g. local
  C->>G: open /ws/hosts/local
  G->>D: start the upstream
  C->>D: hello
  D-->>C: result
\`\`\`

A host does not have to be \`ready\` before a client connects to it: a host nobody is connected to is \`idle\`, and opening a host connection is what makes the gateway reach its daemon.

## \`/ws\`: the gateway connection {#gateway-connection}

One JSON-RPC message per WebSocket **text** message.

| Refused or closed with | When |
| --- | --- |
| HTTP \`403\` | The gateway refuses the request's \`Origin\` |
| Close \`1001\` | The gateway is shutting down |
| Close \`1003\` | The client sent a binary message |
| Close \`1008\` | \`gateway.hello\` was refused; the error response comes first |

## \`/ws/hosts/<id>\`: a host connection {#host-connection}

\`<id>\` is the \`id\` of a [\`GatewayHost\`](/reference/types#GatewayHost) from [\`gateway.hosts.watch\`](${methodLink("gateway.hosts.watch")}). JSON-RPC messages are **text** messages; every other [frame](/frames) is a **binary** message holding \`u8 kind · body\`.

| Refused or closed with | When |
| --- | --- |
| HTTP \`403\` | The gateway refuses the request's \`Origin\` |
| HTTP \`404\` | The gateway has no host \`<id>\` |
| Close \`4000\` | The upstream ended after it was live, or sent a bad frame |
| Close \`4001\` | The upstream could not be opened; the close reason says why |
| Close \`4003\` | The gateway is shutting down |
| Close \`4004\` | The host's daemon is restarting |

[Host connections](/transport#host-connections) says what a client does after each close code.
`;
}

function methodSection(m: MethodEntry, level: number): string[] {
  const hashes = "#".repeat(level);
  const lines = [`${hashes} \`${m.name}\` {#${anchor(m.name)}}`, "", badges(m), ""];
  if (m.doc) lines.push(prose(m.doc), "");
  lines.push(...signature(m), "");
  const examples = readExamples(m.name);
  if (examples.length) {
    lines.push(`${hashes}# Examples`, "");
    for (const example of examples) lines.push(...renderExample(example));
  }
  return lines;
}

function badges(m: MethodEntry): string {
  const peer = m.endpoint === "gateway" ? "gateway" : "daemon";
  const flow = {
    request: `client → ${peer}, answered`,
    notification: `client → ${peer}, not answered`,
    event: `${peer} → client, not answered`,
  }[m.direction];
  return `**${capitalize(m.direction)}** · ${m.endpoint} connection · ${flow}`;
}

function signature(m: MethodEntry): string[] {
  const rows: string[] = [];
  const label = m.direction === "request" ? "Params" : "Payload";
  rows.push(`- **${label}:** ${m.params ? typeOf(m.params) : "none (omit `params`)"}`);
  if (m.direction === "request") rows.push(`- **Result:** ${m.result ? typeOf(m.result) : "none"}`);
  if (m.errors.length) rows.push(`- **Errors:** ${m.errors.map(errorLink).join(", ")}`);
  return rows;
}

function renderExample(example: Example): string[] {
  const lines = [`**${example.title}**`, ""];
  const blocks: [string, Schema | undefined][] = [
    ["→ request", example.request],
    ["← response", example.response],
    ["← event", example.event],
    ["→ notification", example.notification],
  ];
  for (const [title, message] of blocks) {
    if (message)
      lines.push(`\`\`\`json title="${title}"`, JSON.stringify(message, null, 2), "```", "");
  }
  return lines;
}

function typesPage(): string {
  const names = Object.keys(defs).sort((a, b) => a.localeCompare(b));
  const lines = [
    frontMatter({ title: "Types", sidebar_position: 4 }),
    "# Types",
    "",
    "Every type the methods carry, from `schema/protocol.schema.json`. Field names are as on the wire.",
    "A field marked optional may be absent; `| null` means it may be `null`.",
    "",
    "**Open enums.** Every enum may gain values in a newer protocol build. A reader MUST accept a value",
    "it does not know and treat it as the enum's `unknown` value rather than failing the message.",
    "",
  ];
  for (const name of names) {
    const schema = defs[name] ?? {};
    lines.push(`## ${name} {#${name}}`, "");
    if (schema.description) lines.push(prose(schema.description), "");
    lines.push(...typeBody(schema), "");
    const users = usedBy.get(name);
    if (users?.size) {
      lines.push(
        `Used by: ${[...users].map((m) => `[\`${m}\`](${methodLink(m)})`).join(", ")}`,
        "",
      );
    }
  }
  return `${lines.join("\n")}\n`;
}

function typeBody(schema: Schema): string[] {
  if (schema.properties) return fieldTable(schema);
  if (schema.oneOf) return schema.oneOf.flatMap((variant: Schema) => variantBody(variant));
  if (schema.enum)
    return [`One of: ${schema.enum.map((v: unknown) => `\`${JSON.stringify(v)}\``).join(", ")}.`];
  if (schema.anyOf) return [`Any of: ${schema.anyOf.map(typeOf).join(", ")}.`];
  if (schema.type === "object") return ["An object with no fields: `{}`."];
  return [`Type: ${typeOf(schema)}.`];
}

function variantBody(variant: Schema): string[] {
  if (variant.const !== undefined) {
    return [
      `- \`${JSON.stringify(variant.const)}\`${variant.description ? `: ${inline(variant.description)}` : ""}`,
    ];
  }
  if (variant.enum) {
    return variant.enum.map((v: unknown) => `- \`${JSON.stringify(v)}\``);
  }
  const tag = Object.entries(variant.properties ?? {}).find(
    ([, p]) => (p as Schema).const !== undefined,
  );
  if (tag) {
    const [key, prop] = tag as [string, Schema];
    const rest = { ...variant, properties: { ...variant.properties } };
    delete rest.properties[key];
    const head = `- \`${key}: ${JSON.stringify(prop.const)}\`${variant.description ? `: ${inline(variant.description)}` : ""}`;
    if (!Object.keys(rest.properties).length) return [head];
    return [head, "", ...fieldTable(rest).map((l) => `  ${l}`), ""];
  }
  const keys = Object.keys(variant.properties ?? {});
  if (keys.length === 1 && variant.additionalProperties === false) {
    const key = keys[0] as string;
    const inner = variant.properties[key] as Schema;
    const head = `- \`{ "${key}": … }\`${variant.description ? `: ${inline(variant.description)}` : ""}`;
    if (!inner.properties) return [`${head} with ${typeOf(inner)}`];
    return [head, "", ...fieldTable(inner).map((l) => `  ${l}`), ""];
  }
  return [`- ${typeOf(variant)}`];
}

function fieldTable(schema: Schema): string[] {
  const required = new Set<string>(schema.required ?? []);
  const rows = ["| Field | Type | Description |", "| --- | --- | --- |"];
  for (const [name, prop] of Object.entries(schema.properties ?? {})) {
    const p = prop as Schema;
    const optional = required.has(name) ? "" : " _(optional)_";
    rows.push(
      `| \`${name}\`${optional} | ${cell(typeOf(p))} | ${cell(inline(p.description ?? ""))} |`,
    );
  }
  return rows;
}

function typeOf(schema: Schema | boolean): string {
  if (schema === true || (typeof schema === "object" && !Object.keys(schema).length))
    return "any JSON";
  if (typeof schema !== "object") return "never";
  if (schema.$ref) {
    const name = refName(schema.$ref);
    return `[${name}](/reference/types#${name})`;
  }
  if (schema.const !== undefined) return `\`${JSON.stringify(schema.const)}\``;
  if (schema.anyOf) return schema.anyOf.map(typeOf).join(" | ");
  if (schema.oneOf) return schema.oneOf.map(typeOf).join(" | ");
  if (schema.enum) return schema.enum.map((v: unknown) => `\`${JSON.stringify(v)}\``).join(" | ");
  const types: string[] = Array.isArray(schema.type)
    ? schema.type
    : schema.type
      ? [schema.type]
      : [];
  const rendered = types.map((type) => {
    switch (type) {
      case "array":
        return `${typeOf(schema.items ?? true)}[]`;
      case "object":
        if (schema.additionalProperties && schema.additionalProperties !== false) {
          return `map of string → ${typeOf(schema.additionalProperties)}`;
        }
        return "object";
      case "integer":
        return schema.format ? `integer (${schema.format})` : "integer";
      default:
        return type;
    }
  });
  return rendered.length ? rendered.join(" | ") : "any JSON";
}

function errorsPage(): string {
  const codes = errorCodes();
  const lines = [
    frontMatter({ title: "Errors", sidebar_position: 5 }),
    "# Errors",
    "",
    "## JSON-RPC codes",
    "",
    "`error.code` is always one of JSON-RPC's own codes:",
    "",
    "| Code | Name | Meaning |",
    "| --- | --- | --- |",
    ...JSONRPC_ERRORS.map(([code, name, meaning]) => `| \`${code}\` | ${name} | ${meaning} |`),
    "",
    "## Protocol errors",
    "",
    "A protocol error is `-32000` (or `-32602` for `SETTINGS_INVALID`) with `data.code` naming it and",
    "`data.detail` carrying what that code documents. A reader MUST treat a `data.code` it does not know",
    "as `UNKNOWN`: the numeric code still says what class of failure it is.",
    "",
    "`HELLO_REQUIRED` and `MODULE_UNAVAILABLE` can answer any request; the method pages list the rest.",
    "",
  ];
  for (const { code, description } of codes) {
    const users = methods
      .filter((m) => m.errors.includes(code))
      .map((m) => `[\`${m.name}\`](${methodLink(m.name)})`);
    lines.push(`### \`${code}\` {#${code}}`, "");
    if (description) lines.push(prose(description), "");
    if (users.length) lines.push(`Returned by: ${users.join(", ")}`, "");
  }
  return `${lines.join("\n")}\n`;
}

function errorCodes(): { code: string; description: string }[] {
  const out: { code: string; description: string }[] = [];
  for (const variant of defs.ErrorCode?.oneOf ?? []) {
    if (variant.const !== undefined)
      out.push({ code: variant.const, description: variant.description ?? "" });
    for (const code of variant.enum ?? []) out.push({ code, description: "" });
  }
  return out;
}

function glossaryPage(): string {
  const body = readFileSync(join(repo, "GLOSSARY.md"), "utf8");
  return `${frontMatter({ title: "Glossary", sidebar_position: 6 })}${body}`;
}

// For each type, the methods whose params or result reach it.
function typeUsage(): Map<string, Set<string>> {
  const usage = new Map<string, Set<string>>();
  for (const m of methods) {
    const seen = new Set<string>();
    const queue = [m.params, m.result].filter(Boolean) as Schema[];
    while (queue.length) {
      const schema = queue.pop();
      for (const ref of refsIn(schema)) {
        if (seen.has(ref)) continue;
        seen.add(ref);
        if (defs[ref]) queue.push(defs[ref]);
      }
    }
    for (const name of seen) {
      if (!usage.has(name)) usage.set(name, new Set());
      usage.get(name)?.add(m.name);
    }
  }
  return usage;
}

function refsIn(value: unknown): string[] {
  if (Array.isArray(value)) return value.flatMap(refsIn);
  if (value && typeof value === "object") {
    return Object.entries(value).flatMap(([key, v]) =>
      key === "$ref" && typeof v === "string" ? [refName(v)] : refsIn(v),
    );
  }
  return [];
}

function readExamples(method: string): Example[] {
  const dir = join(repo, "test-vectors", "messages");
  return readdirSync(dir).includes(`${method}.json`)
    ? readJson<Example[]>(join(dir, `${method}.json`))
    : [];
}

// Rustdoc links (`[`X`]`, `[`X`](crate::path::X)`) become type links or plain code.
function prose(text: string): string {
  return text.replace(/\[`([^`\]]+)`\](\([^)]*\))?/g, (_, name: string) =>
    defs[name] ? `[\`${name}\`](/reference/types#${name})` : `\`${name}\``,
  );
}

function inline(text: string): string {
  return prose(text).replace(/\s*\n\s*/g, " ");
}

function cell(text: string): string {
  return text.replace(/\|/g, "\\|");
}

function firstSentence(text: string): string {
  const flat = inline(text);
  const end = flat.search(/\.(\s|$)/);
  return end === -1 ? flat : flat.slice(0, end + 1);
}

function methodLink(name: string): string {
  const group = GROUPS.find((g) => g.owns(name));
  return `/reference/${group?.dir}/${group?.slug}#${anchor(name)}`;
}

function errorLink(code: string): string {
  return `[\`${code}\`](/reference/errors#${code})`;
}

function anchor(method: string): string {
  return method.replace(/\./g, "-");
}

function refName(ref: string): string {
  return ref.replace("#/$defs/", "");
}

function capitalize(text: string): string {
  return text.charAt(0).toUpperCase() + text.slice(1);
}

function group(
  module: string,
  dir: string,
  slug: string,
  title: string,
  summary: string,
  owns: (method: string) => boolean,
): Group {
  return { module, dir, slug, title, summary, owns };
}

function ns(prefix: string): (method: string) => boolean {
  return (m) => m.startsWith(`${prefix}.`);
}

function frontMatter(fields: Record<string, string | number>): string {
  const body = Object.entries(fields)
    .map(([k, v]) => `${k}: ${typeof v === "string" ? JSON.stringify(v) : v}`)
    .join("\n");
  return `---\n${body}\ncustom_edit_url: null\n---\n\n`;
}

function readJson<T>(path: string): T {
  return JSON.parse(readFileSync(path, "utf8")) as T;
}
