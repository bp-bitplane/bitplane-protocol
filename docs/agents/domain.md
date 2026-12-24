# Domain Docs

How the engineering skills should consume this repo's domain documentation when exploring the codebase.

## Before exploring, read these

- **`GLOSSARY.md`** at the repo root: the terms every bitplane tool shares. This is their only definition; a term only one tool uses belongs to that tool's glossary.
- **The spec** in `docs/`, starting at `docs/index.md`: one page per part of the protocol.
- **The architecture docs**, `../bitplane-docs/docs/architecture/` when that sibling checkout exists, or [online](https://bitplane.cloud/docs/architecture/overview): how the daemon, gateway and clients fit together.

## Use the glossary's vocabulary

When your output names a domain concept (in an issue title, a refactor proposal, a hypothesis, a test name), use the term as defined in `GLOSSARY.md`. Don't drift to synonyms the glossary explicitly avoids.

If the concept you need isn't in the glossary yet, that's a signal: either you're inventing language the project doesn't use (reconsider) or there's a real gap (note it for `/domain-modeling`).

## Decisions

The reasons behind past decisions are kept outside this repo. The docs and the code say how things work today; don't look for ADRs here or add them.
