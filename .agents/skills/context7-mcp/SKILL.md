---
name: context7-mcp
description: Fetch version-specific documentation for library, framework, SDK, API, CLI or cloud-service questions, including Rust dependencies and Foundry.
---

# Dependency documentation

Use Context7 for setup, configuration, migration and questions that depend
on an external API. For local business logic, follow the implementation and
its tests.

1. Check the versions and features in `core/Cargo.toml`, `Cargo.lock`,
   `rust-toolchain.toml`, `.foundry-version` or `contracts/foundry.toml`.
2. Unless the user supplied an exact `/org/project` ID, call
   `resolve-library-id` with the library name and a specific question.
   Prefer official sources matching the package, version and topic. Compare
   snippet coverage, reputation and benchmark scores when results overlap.
3. Call `query-docs` with the chosen ID and one question per concept. Combine
   concepts when the question concerns their interaction. Keep credentials,
   private source, logs and participant records out of queries.
4. Cite the relevant documentation, name the version and point out any
   difference between the documentation and the installed package.

Use the contributor's configured Context7 server. The commented example in
[`.codex/config.toml`](../../../.codex/config.toml) shows an optional local
server. Keep credentials in user settings.
