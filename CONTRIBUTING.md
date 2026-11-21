# Contributing

Thanks for helping! Issues and pull requests are welcome, in English or Spanish.

1. Fork and clone, then `npm install`.
2. Keep state logic in `src-tauri/src/island.rs` and add a test for every new transition rule (`npm test`).
3. The island is **read-only by design**: pull requests that approve permissions or send input to agents
   need an issue and discussion first.
4. Run `npx tsc` and `npm test` before opening the pull request; CI runs both on Windows.

Releases: bump the version in `package.json`, `src-tauri/Cargo.toml` and `src-tauri/tauri.conf.json`, then push a
`vX.Y.Z` tag. The Release workflow builds `ai-agent-island-x64.exe` and publishes it with its checksum.
