# Thinky

A native infinite canvas for images, rectangles, plain text and directed connections. Workspaces have independent documents and camera bookmarks. Thinky reopens the most recently active workspace, or the workspace overview when none is open, and follows macOS light or dark appearance.

![Thinky workspace with connected notes, a selected image, the vertical tool rail and the contextual toolbar](screenshots/readme.png)

## Run on Apple Silicon

From Nushell:

```nu
cd ~/dev/scratch/thinky
nix develop
cargo run --locked
```

Requires Nix/Lix with flakes and Metal-capable macOS. The locked development shell supplies Rust, Cargo, libclang and the macOS SDK. Cargo caches downloads in `.cargo-local/` and builds in `target/`. The Nix tools are available within the shell; no profile installation is needed.

GPUI is pinned to the official **0.2.2** release with `runtime_shaders` and `font-kit`. Runtime shader compilation uses the system Metal driver. The native window was built and launched on arm64 with the Nix macOS 14.4 SDK, without full Xcode, a selected developer directory or an offline Metal compiler. The text editor is GPUI Component **0.5.1**'s plain input on that same GPUI release.

## Use

- **Workspaces:** click **+** for new and open actions. The overview icon after the window controls shows the overview without closing tabs. Click a tab to switch, double-click its label to rename it, or close it with its × button. Closing a workspace keeps its document and camera saved; closing the last one returns to the overview.
- **Tools:** the vertical rail starts at the canvas’s upper right. Click its first icon to collapse or expand it, or drag that icon to move it. Press V, H, R, A or T to switch between Select, Pan, Rectangle, Arrow and Text; tooltips show each shortcut. The active tool continues working while collapsed.
- **Navigate:** scroll to pan, hold Space to drag-pan, or drag empty space with Select. Cmd-scroll zooms at the pointer; Cmd-0 restores 100% around the viewport center. GPUI 0.2.2 does not expose native magnification events.
- **Create:** Cmd-V pastes a clipboard image. Drag with Rectangle. Drag with Arrow from one object to another, or drag the selected object’s small right-edge connector. Click with Text, or double-click empty space with Select. Double-click existing text in Select to edit inline.
- **Arrange:** drag objects with Select. The floating selection controls duplicate or delete an object; Cmd-D also duplicates, and Delete or Backspace deletes the selection. Click a connection to select and delete it. Escape cancels the current drag; otherwise it clears selection and returns to Select. Inside a text field, typing and clipboard commands belong to the editor.

## Local data

`~/Library/Application Support/thinky/workspaces.json` is the versioned book. Original encoded images live separately under `assets/`; duplication reuses the asset. Writes replace the manifest atomically. A per-book lock prevents conflicting writers. Thinky reports unreadable, unsupported or invalid manifests and missing assets rather than opening an empty replacement.

## Verify

Inside `nix develop`:

```sh
cargo fmt --check
cargo check --locked
cargo test --locked
```

Tests cover camera transforms, workspace isolation and reopening, corrupt data, and attachment geometry in horizontal, vertical, diagonal, close and reversed arrangements. GPUI interaction tests drive the application view through tool changes, drawing, contextual actions, text editing, image paste, the overview, workspace creation, renaming, closing, reopening and adjacent selection, plus rail dragging, collapsing and viewport clamping. Their clipboard is isolated from your system clipboard.

**Screenshot limitation:** the released GPUI 0.2.2 test platform does not rasterize its scene. It has neither `HeadlessAppContext::capture_screenshot` nor `Window::render_to_image`, so there is no offscreen PNG command. System appearance transitions, real screenshot paste and IME composition still need hands-on verification.

See [DESIGN.md](DESIGN.md) for the interaction brief and [themes/](themes/) for the authoritative colors.
