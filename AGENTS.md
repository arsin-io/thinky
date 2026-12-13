# Thinky — agent instructions

Thinky is a small experimental macOS application. Build the real application, not throwaway demonstrations. Read `DESIGN.md`, the two theme JSON files, and the three screenshots in `references/` before implementing visual decisions. `PROMPT.md` describes the initial task; later user instructions supersede its milestone.

- Rust + official GPUI; macOS Apple Silicon first. No web frontend or alternative GUI toolkit.
- Nix/Lix for the local development environment; Cargo for Rust dependencies. Pin GPUI and its companion crates consistently. Commit-ready lockfiles, no automatic commits or pushes unless requested.
- Keep one binary and simple modules. No ECS, plugin system, server, database, renderer fork, or elaborate abstractions.
- Workspaces are independent canvases, not tabs into a shared document. Keep document content separate from camera and transient UI state.
- Use the provided Tangere JSON colors as the source of truth. Centralize semantic theme roles. No scattering literal UI colors through widgets.
- Recessed top workspace tabs and a raised rounded canvas. Neutral window shell; exact upstream Tangere palette. Flat, opaque contextual toolbar and movable non-modal tool palette, no Liquid Glass or backdrop blur. No dot pattern or canvas grid.
- Connections are object-to-object only. Do not implement free endpoints, internal image annotations, routing, or generalized graph infrastructure.
- Only implement the current requested milestone; do not build speculative future features.
- Prefer official GPUI examples and source matching the chosen revision. Read relevant code selectively. If an API is absent, use the smallest viable fallback and report the limitation. Do not fork GPUI or add native bridges without discussion.
- Keep the interaction responsive; visual polish matters more than broad functionality. Avoid rebuilding or decoding image assets on every frame.
- Run `cargo fmt --check`, `cargo check`, and applicable `cargo test`. Launch the actual application when local permissions and environment permit. Distinguish tests run from manual checks not performed.
- Do not modify global Nix, shell, Xcode or editor configuration, install global packages, or delete user files without permission. Keep dependencies local to this project.
- Report changes, run commands, important tradeoffs and blockers concisely. Stop at the milestone boundary.
