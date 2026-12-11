# Dioxus frontend migration

The app remains a Tauri v2 application: Rust commands, plugins, tray, updater and window management stay in `src-tauri`. The new UI target is Dioxus Web compiled to WebAssembly and served as static frontend assets to Tauri.

For this first migration stage, `scripts/sync-dioxus-assets.mjs` copies the current `ui/` assets and translates the existing body markup from `ui/index.html` to `src/legacy.rs` with `dx translate`. Dioxus renders that markup; after its first mount, `src/main.rs` loads the existing `ui/app.js` controller. This deliberately preserves every existing page, action, event listener and Tauri `invoke` contract while the screens are moved to native Dioxus components incrementally. It is a compatibility bridge, not a claim that the JavaScript controller has already been replaced.

## Commands

- `npm run ui:dev` syncs assets and starts the Dioxus Web development server at port 8080.
- `npm run ui:build` syncs assets and writes a production WebAssembly bundle to `target/dx/bunt-dioxus-ui/release/web/public`.
- `npm run dev` starts the full Tauri app; Tauri runs the Dioxus dev server through its `beforeDevCommand` hook.
- `npm run build` builds the Tauri application and its Dioxus frontend.

The WebAssembly target (`wasm32-unknown-unknown`) and Dioxus CLI 0.7.10 are required. The Windows build workflow installs both before invoking the regular Tauri build.

## Next migration work

Move one page at a time from the generated `legacy` component and delegated JavaScript controller into Dioxus components, typed Rust UI state and a small typed Tauri IPC/event layer. Retain the command names, argument casing, payloads and event semantics in `src-tauri/src/lib.rs`; remove the JS compatibility layer only after parity and regression checks for all service, profile, progress, security, settings and titlebar flows.
