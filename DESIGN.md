# Thinky

Capture → Arrange → Connect → Annotate.

A native space for collecting and connecting ideas. The canvas is the product; the surrounding UI should be quiet. Thinky is a personal experimental tool, not a full whiteboard or diagram editor.

## Workspaces

A workspace is a named, independent canvas. Examples: `Neurocomputing`, `Interaction nets`, `Thinky ideas`. A workspace owns its own objects, connections, camera bookmark and assets (logically; physical asset storage can be shared later). Switching workspaces must never mix their objects or selection state.

Open directly into the most recently used workspace, or `Untitled` on the first launch. Use a horizontal workspace tab strip at the top, clear of native window controls. The tabs sit in the recessed window shell, inspired by Uni, OpenCode Rune and Rex by Superlogical. Inactive tabs blend into the shell; the active tab shares the canvas surface and visually flows into it, with soft rounded upper corners. A compact plus creates a workspace; a tab context menu renames it. Keep the row scrollable if necessary. No permanent sidebar, dashboard, project tree, nested workspaces, tags, or workspace deletion in the first milestone. Do not confuse workspace naming with appearance: visual theme is app-wide initially.

Keep the current camera independently for each workspace. When switching, restore that workspace's view and clear selection. Initial empty workspace camera is origin/100%.

## Canvas

A slightly inset, raised, rounded white or black infinite surface, no dot pattern, grid, rulers, minimap, or persistent inspector. Use world coordinates for all object geometry and a camera to transform it to logical screen pixels. Camera position is the world coordinate at the viewport origin; screen = (world - camera_position) * zoom; invert that mapping for hit testing. Cursor-anchored zoom must preserve the world position beneath the anchor. Use one transform for painting and interaction. Keep screen-space chrome outside the transform. The canvas viewport has a modest 6–8 px outer inset, 8–12 px corner radius and subtle separation from the neutral window shell. Clip world rendering and interaction to this viewport. The active tab and canvas should read as one foreground surface; no heavy border or nested cards.

Initial media type is images from the system clipboard. Rectangle and plain text are drawable object kinds, not media imports. Future PDFs and web links are distinct media kinds, not requirements to embed a browser or PDF renderer today. Leave a straightforward enum boundary; do not add unused variants, dependencies, or generalized media pipelines now.

Image paste: use the actual macOS screenshot/image clipboard, including screenshots copied with Cmd-Control-Shift-4. Place the new image near the pointer if it is inside the canvas, otherwise center of the visible viewport. Preserve aspect ratio and source resolution, initially fit oversized images to a reasonable viewport fraction. Select the new object. Unsupported clipboard content should fail gracefully. Drag moves the object in world space. Selected image has a thin outline and unobtrusive corner resize handles when resizing is implemented. Do not add decorative cards around images.

## Input

| Input | Behavior |
| --- | --- |
| Cmd-V | Paste image into active workspace |
| V / H / R / A / T | Activate Select / Pan / Rectangle / Arrow / Text tool |
| Cmd-D | Duplicate selected object |
| Click object (Select tool) | Select topmost object |
| Drag object (Select tool) | Move object |
| Click empty canvas | Deselect |
| Drag empty canvas (Select tool) | Pan |
| Drag anywhere (Pan tool) | Pan, without selecting or moving objects |
| Drag empty canvas (Rectangle tool) | Preview and create a rectangle |
| Drag from object to another (Arrow tool) | Create an attached connection |
| Click empty canvas (Text tool) | Create and focus a text object |
| Trackpad two-finger scroll | Pan |
| Pinch | Zoom about gesture location if available in pinned GPUI |
| Cmd-scroll | Cursor-anchored zoom fallback |
| Cmd-0 | Reset zoom to 100%, keeping viewport center stable |
| Escape | Cancel an active gesture or clear selection |
| Delete / Backspace | Delete selected object (not while editing text) |
| Double-click empty canvas | Create text in Select mode |
| Drag from connection affordance | Connect objects |

Clamp zoom to a useful initial range, suggested 10–800%. Avoid simultaneous pan and object drag. Toolbar input must never propagate into the canvas. No multi-selection, marquee, snapping or keyboard customization yet. Native pinch is desirable but not a hard dependency on an unavailable GPUI API; document the fallback. Undo/redo is a later milestone, not implied by the table.

## Tool palette and contextual toolbar

Two distinct surfaces, both following `references/toolbar-style.png`: opaque, rounded, restrained outline icons, quiet shadows, compact spacing, Tangere active accents. No glass or backdrop blur.

### Tool palette — what to do

A small tools icon is always reachable at the upper-right **inside the canvas viewport**. Clicking opens a floating non-modal panel over the canvas, initially near that corner. It is modal-looking but must never block drawing or dim the canvas. No separate window, backdrop or focus trap.

- A small header/grip moves the panel in screen coordinates; clamp it to the viewport and keep it reachable after resize.
- Minimize collapses it to a small draggable header showing the active tool; close hides it entirely. The top-right launcher reopens it at its last valid position. Hiding or minimizing does not change the active tool. Keep the launcher above overlays and avoid overlapping it.
- Tools are Select, Pan, Rectangle, Arrow, Text. Use one mutually exclusive active tool and a clear selected state. Clicking a tool activates it without closing the panel. Select is the default. Stay in the chosen tool after completing an action; Escape cancels a gesture first, otherwise returns to Select and clears selection. Space temporarily pans when not editing text.
- Rectangle drag previews an outline, then commits a world-space rectangle with stable ID, default thin neutral stroke and canvas-colored fill. Ignore zero-area drags. It can move, be deleted, duplicated and connected like an image. Arrow drag starts on an object and ends on another object in the active workspace; invalid drops cancel. Text click creates a plain editable object.
- Tooltips and accessible labels identify icons. Only expose working tools. Add future drawables as small additions to the same tool list, not new sidebars or a plugin system.
- Panel movement and controls consume pointer events and do not move the camera, create objects or change canvas selection. The rest of the canvas remains interactive. Tool and panel state are view state, not document geometry. One panel per window; retain position and visibility while switching workspaces (persistence across launches optional).

### Contextual toolbar — what to do to the selection

`references/contextual-toolbar.png` specifies placement: show near the selected object, above with a small gap, flip below or clamp within the viewport as needed. Keep screen-sized at all zoom levels. Hide when selection clears or is entirely offscreen. It must not take layout space or overlap the tool palette when a reasonable alternative placement exists. During an active drawing gesture hide it if it obstructs the interaction. Start with working Duplicate and Delete; expand with type-specific actions later. No placeholder controls or permanent inspector.

## Connections

`references/connections.png` is the line-work reference: carefully shaped smooth curves, thin strokes, small arrowheads, and breathing room. It is not a request to implement interaction nets or copy its dashed enclosures.

Connections are object-oriented: source and target reference existing object IDs in the same workspace. Each anchor stores an object edge and a normalized offset along that edge; endpoints update when objects move or resize. No empty-canvas endpoints, arbitrary interior anchors, cross-workspace connections, or automatic layout. Start with a single directed connection style.

Use cubic Bézier curves with control points extending outward from the source and target boundary normals. Set handle lengths based on separation and adapt for short distances, with sensible limits to avoid excessive loops. Choose a target edge consistent with the gesture. Use the terminal tangent for open arrowheads. Stroke joins and caps should be smooth, arrows small and unfilled. Starting visual targets: 1.25 logical px line and 7–9 px arrowhead length at 100%. Use a consistent screen-space stroke policy and a wider invisible hit target. Visually test horizontal, vertical, diagonal, nearby and reversed arrangements. Move connected objects and verify continuity. Connections render under objects. Deleting an object removes its incident connections. No curve editing, labels, automatic obstacle routing or edge styles yet.

## Text

Plain editable text objects; Text tool click or Select-mode double-click on empty canvas creates one and focuses it; double-click existing text edits inline. System font, default 16 logical px at 100%, left aligned. Use GPUI text input APIs, not a homemade keyboard buffer. Support normal macOS editing, clipboard and IME as provided by the selected implementation. Text should be spatially placed and connectable like images. No rich text, Markdown, font panel or handwritten ink.

## Theme

Both variants live in `themes/`. Use the JSON `ui` semantic roles in a centralized Theme implementation. Follow system appearance by default. An app-wide System / Light / Dark setting may be exposed through the native menu when feasible; do not add a settings screen. Retain exact upstream Tangere accents and foreground from JSON and keep any new role centralized. Persist the appearance override if implemented.

- Canvas: pure white or black, no background texture. Neutral recessed window shell: #EEEEEE light / #303030 dark. Active workspace tab blends into canvas.
- Typography: macOS system font, normal weights; small UI labels.
- Toolbar: 40–44 logical px high, ~10–12 px corner radius, 18–20 px icons, generous but compact hit targets; 8–10 px gap from selected object.
- Selection: thin 1–1.5 px outline, accent from Tangere, small 6–8 px handles; no heavy glow.
- Lines: ~1.25 px with rounded caps and restrained color.
- Shadows: only floating controls, subtle; no shadow on ordinary canvas objects.
- All sizes are design starting points, not exact pixel requirements.

## Model and persistence

Keep the following concepts distinct (illustrative, not prescribed Rust interfaces):

```text
Application
  active_workspace_id
  workspaces
  appearance

Workspace
  id, name
  document { objects, connections }
  camera { position, zoom }

Object
  id, bounds, content
  Content::Image { asset_id } | Rectangle | Text { text }

Connection
  id, source_anchor, target_anchor
  Anchor { object_id, edge, offset }

Interaction
  selection, active_tool, active_gesture, hover, text_editing
  palette { position, visibility: expanded | minimized | hidden }
```

Stable object IDs, independent of vector indices. Render order may simply be vector order. Do not store GPU handles, screen coordinates, transient selection, or decoded image caches in the persistent model. UI state belongs to the active view; camera bookmarks may be serialized with workspace metadata.

Proposed local persistence for the first milestone: use the standard macOS user application data directory (resolve via a suitable platform API), under `thinky/`, not the repository. Simple versioned JSON workspace metadata/documents and separate encoded image assets. A single manifest plus asset files is acceptable. Preserve original image resolution, avoid base64 in JSON, do not use a database. Save completed changes, not every drag frame; write JSON through a temporary file then replace it atomically. Write assets before documents reference them. Do not silently overwrite corrupt data; report failures. No sync, migration system, or elaborate garbage collector. Retaining an unreferenced asset after deletion is acceptable initially.

## Implementation milestones

| Milestone | Result |
| --- | --- |
| 00 | Nix/Cargo/GPUI foundation, themes, native window with raised canvas and workspace tabs |
| 01 | Independent workspaces, persistence, pan/zoom, image paste/move/select, contextual toolbar, floating palette with Select/Pan/Rectangle |
| 02 | Object-to-object connections and Arrow tool |
| 03 | Plain text objects and Text tool |
| 04 (later) | Resize refinement, undo/redo and interaction polish |
| Later | PDFs, web links, further drawables and contextual actions |

The initial prompt targets 00–03 as sequential checkpoints in the actual app; do not add an icon before its tool works. Stop before 04. If a substantial blocker arises, report the completed checkpoint and stop rather than inventing a workaround. No AI, collaboration, export, browser/PDF embedding, grouping, freehand ink or sync in the initial build.
