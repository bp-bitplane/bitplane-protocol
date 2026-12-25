# bitplane-protocol

Wire protocol shared by the bitplane stack: schema plus Rust and TypeScript types, no logic. Hosts the stack's cross-cutting issues and wayfinder maps; the [roadmap issue](https://github.com/bp-bitplane/bitplane-protocol/issues/71) indexes the maps and holds the context they share.

## Agent skills

### Issue tracker

GitHub issues across the `bp-bitplane` repos, collected on org Project #1; cross-cutting work goes in `bitplane-protocol`. See `docs/agents/issue-tracker.md`.

### Domain docs

`GLOSSARY.md` at the repo root defines the terms the whole stack shares. See `docs/agents/domain.md`.

## Generated files

The Rust types in `crates/bitplane-protocol` are the source. After changing them, run `cargo run -p codegen` and commit what it rewrites: `ts/src/generated.ts`, `ts/src/schema.ts`, `ts/src/schema.check.ts` and `schema/`. The codegen tests fail when those are stale.

The PTY frames are the exception: they are written by hand in Rust and in `ts/src/frames.ts`, and `test-vectors/` keeps the two in step.

## Checks

`cargo test --workspace` covers the Rust side. `ts/` and `website/` are separate pnpm projects; run `pnpm check` in the one you changed. A change to `docs/`, `schema/` or `GLOSSARY.md` can break `website/`.
