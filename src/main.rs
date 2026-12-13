mod chrome;
mod connections;
mod editor;
#[cfg(test)]
mod interaction_tests;
mod model;
mod rail;
use rail::ToolRail;
mod store;
mod theme;
mod view;

use chrome::*;
use connections::*;
use editor::*;
use gpui::{prelude::*, *};
use gpui_component::{
    Root,
    input::{InputEvent, InputState},
};
use model::*;
use std::time::Duration;
use store::Store;
use theme::theme;
use uuid::Uuid;

#[derive(Copy, Clone, PartialEq)]
enum Tool {
    Select,
    Pan,
    Rectangle,
    Arrow,
    Text,
}
impl Tool {
    const GROUPS: &[&[Self]] = &[
        &[Self::Select, Self::Pan],
        &[Self::Rectangle, Self::Arrow, Self::Text],
    ];
    fn label(self) -> &'static str {
        match self {
            Self::Select => "Select",
            Self::Pan => "Pan",
            Self::Rectangle => "Rectangle",
            Self::Arrow => "Arrow",
            Self::Text => "Text",
        }
    }
    fn icon(self) -> &'static str {
        match self {
            Self::Select => "select",
            Self::Pan => "pan",
            Self::Rectangle => "rectangle",
            Self::Arrow => "arrow",
            Self::Text => "text",
        }
    }
    fn shortcut(self) -> &'static str {
        match self {
            Self::Select => "V",
            Self::Pan => "H",
            Self::Rectangle => "R",
            Self::Arrow => "A",
            Self::Text => "T",
        }
    }
    fn from_key(key: &str) -> Option<Self> {
        Some(match key {
            "v" => Self::Select,
            "h" => Self::Pan,
            "r" => Self::Rectangle,
            "a" => Self::Arrow,
            "t" => Self::Text,
            _ => return None,
        })
    }
}
#[derive(Clone, Copy)]
enum Drag {
    Pan { origin: Pos },
    Move { id: Uuid, origin: Pos },
    Rectangle { start: Pos },
    Rail { origin: Pos, dragged: bool },
    Connect { source: Anchor },
}
struct Gesture {
    drag: Drag,
    down: Pos,
    pointer: Pos,
}
struct Thinky {
    store: Store,
    book: Book,
    focus: FocusHandle,
    tool: Tool,
    selected: Option<Uuid>,
    gesture: Option<Gesture>,
    space: bool,
    rail: ToolRail,
    tab_menu: Option<(Uuid, Pos)>,
    add_menu: Option<Pos>,
    home_open: bool,
    editor: Option<Editor>,
    tabs: ScrollHandle,
    pending_save: Option<Task<()>>,
    error: Option<String>,
}

impl Thinky {
    fn new(store: Store, book: Book, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let tabs = ScrollHandle::new();
        if let Some(active) = book.active
            && let Some(index) = book
                .workspaces
                .iter()
                .filter(|w| w.open)
                .position(|w| w.id == active)
        {
            tabs.scroll_to_item(index);
        }
        let focus = cx.focus_handle();
        focus.focus(window);
        cx.observe_window_appearance(window, |_, window, cx| {
            sync_editor_theme(window, cx);
            cx.notify()
        })
        .detach();
        cx.observe_window_activation(window, |this, window, cx| {
            if !window.is_window_active() {
                this.cancel_drag();
                this.space = false;
                cx.notify();
            }
        })
        .detach();
        cx.on_app_quit(|this, cx| {
            this.finish_edit(cx);
            this.cancel_drag();
            this.save();
            async {}
        })
        .detach();
        let entity = cx.weak_entity();
        window.on_window_should_close(cx, move |_, cx| {
            entity
                .update(cx, |this, cx| {
                    this.finish_edit(cx);
                    this.cancel_drag();
                    this.save();
                    cx.notify();
                    this.error.is_none()
                })
                .unwrap_or(true)
        });
        Self {
            store,
            book,
            focus,
            tool: Tool::Select,
            selected: None,
            gesture: None,
            space: false,
            rail: ToolRail::default(),
            tab_menu: None,
            add_menu: None,
            home_open: false,
            editor: None,
            tabs,
            pending_save: None,
            error: None,
        }
    }
    fn doc(&self) -> &Document {
        &self.book.current().expect("an open workspace").document
    }
    fn doc_mut(&mut self) -> &mut Document {
        &mut self.book.current_mut().expect("an open workspace").document
    }
    fn camera(&self) -> Camera {
        self.book.current().expect("an open workspace").camera
    }
    fn save(&mut self) {
        self.pending_save = None;
        match self.store.save(&self.book) {
            Ok(()) => self.error = None,
            Err(e) => self.report(format!("Could not save: {e:#}")),
        }
    }
    fn report(&mut self, message: String) {
        eprintln!("{message}");
        self.error = Some(message);
    }
    fn save_soon(&mut self, cx: &mut Context<Self>) {
        self.pending_save = Some(cx.spawn(async |this, cx| {
            cx.background_executor()
                .timer(Duration::from_millis(240))
                .await;
            this.update(cx, |this, cx| {
                this.save();
                cx.notify()
            })
            .ok();
        }));
    }
    fn switch(&mut self, id: Uuid, window: &mut Window, cx: &mut Context<Self>) {
        self.cancel_drag();
        self.finish_edit(cx);
        let Some(workspace) = self.book.workspaces.iter_mut().find(|w| w.id == id) else {
            return;
        };
        workspace.open = true;
        self.book.active = Some(id);
        self.selected = None;
        self.space = false;
        self.tab_menu = None;
        self.add_menu = None;
        self.home_open = false;
        self.focus.focus(window);
        self.save();
        cx.notify();
    }
    fn home(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.cancel_drag();
        self.finish_edit(cx);
        self.book.active = None;
        self.selected = None;
        self.space = false;
        self.tab_menu = None;
        self.add_menu = None;
        self.home_open = false;
        self.focus.focus(window);
        self.save();
        cx.notify();
    }
    fn new_workspace(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let workspace = Workspace::default();
        let id = workspace.id;
        self.book.workspaces.push(workspace);
        self.switch(id, window, cx);
        let open = self.book.workspaces.iter().filter(|w| w.open).count();
        self.tabs.scroll_to_item(open.saturating_sub(1));
    }
    fn open_workspace(&mut self, id: Uuid, window: &mut Window, cx: &mut Context<Self>) {
        if self.book.workspaces.iter().any(|w| w.id == id) {
            self.home_open = false;
            self.switch(id, window, cx);
        }
    }
    fn close_workspace(&mut self, id: Uuid, window: &mut Window, cx: &mut Context<Self>) {
        self.cancel_drag();
        self.finish_edit(cx);
        let open: Vec<Uuid> = self
            .book
            .workspaces
            .iter()
            .filter(|w| w.open)
            .map(|w| w.id)
            .collect();
        let Some(index) = open.iter().position(|open| *open == id) else {
            return;
        };
        if let Some(workspace) = self.book.workspaces.iter_mut().find(|w| w.id == id) {
            workspace.open = false;
        }
        if self.book.active == Some(id) {
            let remaining: Vec<Uuid> = open.into_iter().filter(|open| *open != id).collect();
            self.book.active = remaining
                .get(index)
                .or_else(|| index.checked_sub(1).and_then(|i| remaining.get(i)))
                .copied();
            self.selected = None;
            self.space = false;
        }
        self.tab_menu = None;
        self.add_menu = None;
        self.save();
        self.focus.focus(window);
        cx.notify();
    }
    fn cancel_drag(&mut self) {
        let Some(g) = self.gesture.take() else { return };
        match g.drag {
            Drag::Pan { origin } => {
                if let Some(workspace) = self.book.current_mut() {
                    workspace.camera.origin = origin;
                }
            }
            Drag::Move { id, origin } => {
                if let Some(o) = self.doc_mut().objects.iter_mut().find(|o| o.id == id) {
                    o.bounds.origin = origin;
                }
            }
            Drag::Rail { origin, .. } => self.rail.position = Some(origin),
            Drag::Rectangle { .. } | Drag::Connect { .. } => {}
        }
    }
    fn begin(&mut self, drag: Drag, p: Pos) {
        self.gesture = Some(Gesture {
            drag,
            down: p,
            pointer: p,
        });
    }
    fn down(&mut self, e: &MouseDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        if self.book.active.is_none() {
            return;
        }
        let v = viewport(window);
        if !inside(v, e.position) || self.gesture.is_some() {
            return;
        }
        self.finish_edit(cx);
        self.focus.focus(window);
        self.tab_menu = None;
        self.add_menu = None;
        // Flush a pending camera bookmark before a cancellable preview changes geometry.
        if self.pending_save.is_some() {
            self.save();
        }
        let cam = self.camera();
        let world = cam.world(e.position, v.origin);
        let hit = self.doc().hit(world).map(|o| (o.id, o.bounds.origin));
        let tool = if self.space { Tool::Pan } else { self.tool };
        let double = tool == Tool::Select && e.click_count == 2;
        if hit.is_none() && (tool == Tool::Text || double) {
            let id = self.doc_mut().insert(
                Rect::new(world, size(px(64.), px(22.))),
                Content::Text {
                    text: String::new(),
                },
            );
            self.edit_text(id, window, cx);
            self.save();
            return;
        }
        if double
            && let Some((id, _)) = hit
            && matches!(self.doc().object(id).unwrap().content, Content::Text { .. })
        {
            self.edit_text(id, window, cx);
            return;
        }
        match (tool, hit) {
            (Tool::Pan, _) => self.begin(Drag::Pan { origin: cam.origin }, e.position),
            (Tool::Select, Some((id, origin))) => {
                self.selected = Some(id);
                self.begin(Drag::Move { id, origin }, e.position);
            }
            (Tool::Arrow, Some((id, _))) => {
                self.start_arrow(
                    Anchor::nearest(self.doc().object(id).unwrap(), world),
                    e.position,
                );
            }
            (Tool::Select, None) => {
                self.selected = self.edge_hit(e.position, v);
                if self.selected.is_none() {
                    self.begin(Drag::Pan { origin: cam.origin }, e.position);
                }
            }
            (Tool::Rectangle, None) => {
                self.selected = None;
                self.begin(Drag::Rectangle { start: world }, e.position);
            }
            _ => {}
        }
        cx.notify();
    }
    fn drag_to(&mut self, p: Pos, v: Rect) {
        let Some(g) = self.gesture.as_mut() else {
            return;
        };
        g.pointer = p;
        let delta = p - g.down;
        match g.drag {
            Drag::Move { id, origin } => {
                let world_delta = delta / self.camera().zoom;
                if let Some(o) = self.doc_mut().objects.iter_mut().find(|o| o.id == id) {
                    o.bounds.origin = origin + world_delta;
                }
            }
            Drag::Pan { origin } => {
                let zoom = self.camera().zoom;
                if let Some(workspace) = self.book.current_mut() {
                    workspace.camera.origin = origin - delta / zoom;
                }
            }
            Drag::Rail {
                origin,
                ref mut dragged,
            } => {
                *dragged |= delta.magnitude() >= 4.;
                if *dragged {
                    self.rail.move_to(origin + delta, v);
                }
            }
            Drag::Rectangle { .. } | Drag::Connect { .. } => {}
        }
    }
    fn start_arrow(&mut self, source: Anchor, p: Pos) {
        self.selected = None;
        self.begin(Drag::Connect { source }, p);
    }
    fn target(&self, source: Anchor, p: Pos, v: Rect) -> Option<Anchor> {
        let local = p - v.origin;
        if !inside(v, p) || self.rail.bounds(v).contains(&local) {
            return None;
        }
        let world = self.camera().world(p, v.origin);
        let o = self.doc().hit(world)?;
        (source.object != o.id).then(|| Anchor::nearest(o, world))
    }
    fn edge_hit(&self, p: Pos, v: Rect) -> Option<Uuid> {
        self.doc()
            .connections
            .iter()
            .rev()
            .find(|c| {
                Curve::between(self.doc(), c.source, c.target, self.camera(), v.origin)
                    .is_some_and(|curve| curve.hit(p))
            })
            .map(|c| c.id)
    }
    fn rectangle(&self, start: Pos, p: Pos, v: Rect) -> Rect {
        let end = self
            .camera()
            .world(p.max(&v.origin).min(&v.bottom_right()), v.origin);
        Rect::from_corners(start.min(&end), start.max(&end))
    }
    fn release(&mut self, p: Pos, v: Rect) {
        self.drag_to(p, v);
        let Some(g) = self.gesture.take() else { return };
        if let Drag::Rail { dragged, .. } = g.drag {
            if !dragged {
                self.rail.toggle(v);
            }
            return;
        }
        if let Drag::Connect { source } = g.drag {
            let Some(target) = self.target(source, p, v) else {
                return;
            };
            let id = Uuid::new_v4();
            self.doc_mut()
                .connections
                .push(Connection { id, source, target });
            self.selected = Some(id);
        }
        if let Drag::Rectangle { start } = g.drag {
            let r = self.rectangle(start, p, v);
            if r.size.width * self.camera().zoom < px(2.)
                || r.size.height * self.camera().zoom < px(2.)
            {
                return;
            }
            self.selected = Some(self.doc_mut().insert(r, Content::Rectangle));
        }
        if p != g.down || matches!(g.drag, Drag::Connect { .. }) {
            self.save();
        }
    }
    fn scroll(&mut self, e: &ScrollWheelEvent, window: &mut Window, cx: &mut Context<Self>) {
        if self.book.active.is_none() {
            return;
        }
        let v = viewport(window);
        if !inside(v, e.position) || self.gesture.is_some() {
            return;
        }
        let delta = e.delta.pixel_delta(px(24.));
        let Some(workspace) = self.book.current_mut() else {
            return;
        };
        let cam = &mut workspace.camera;
        if e.modifiers.platform {
            cam.zoom_at(
                cam.zoom * (f32::from(delta.y) * 0.012).exp(),
                e.position,
                v.origin,
            );
        } else {
            cam.origin -= delta / cam.zoom;
        }
        self.save_soon(cx);
        cx.notify();
    }
    fn duplicate(&mut self) {
        if let Some(mut o) = self.selected.and_then(|id| self.doc().object(id)).cloned() {
            o.bounds.origin += pos(18., 18.) / self.camera().zoom;
            self.selected = Some(self.doc_mut().insert(o.bounds, o.content));
            self.save();
        }
    }
    fn delete(&mut self) {
        if let Some(id) = self.selected.take() {
            self.doc_mut().remove(id);
            self.save();
        }
    }
    fn paste(&mut self, window: &Window, cx: &App) -> anyhow::Result<()> {
        anyhow::ensure!(self.book.active.is_some(), "no open workspace");
        let Some(image) = cx.read_from_clipboard().and_then(|item| {
            item.into_entries().find_map(|entry| match entry {
                ClipboardEntry::Image(i) => Some(i),
                _ => None,
            })
        }) else {
            return Ok(());
        };
        let (width, height) = image::ImageReader::new(std::io::Cursor::new(&image.bytes))
            .with_guessed_format()?
            .into_dimensions()?;
        anyhow::ensure!(width > 0 && height > 0, "empty image");
        let v = viewport(window);
        let mouse = window.mouse_position();
        let cam = self.camera();
        let center = cam.world(if inside(v, mouse) { mouse } else { v.center() }, v.origin);
        let scale = (f32::from(v.size.width) * 0.65 / (width as f32 * cam.zoom))
            .min(f32::from(v.size.height) * 0.65 / (height as f32 * cam.zoom))
            .min(1.);
        let r = Rect::centered_at(
            center,
            size(px(width as f32 * scale), px(height as f32 * scale)),
        );
        let asset = self.store.write_image(&image.bytes)?;
        self.selected = Some(self.doc_mut().insert(r, Content::Image { asset }));
        self.save();
        Ok(())
    }
    fn key(&mut self, e: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let k = &e.keystroke;
        if self.editor.is_some() {
            if k.key == "escape" {
                self.editor = None;
                self.focus.focus(window);
                cx.notify();
            }
            return;
        }
        if self.book.active.is_none() {
            if k.key == "escape" {
                self.tab_menu = None;
                self.add_menu = None;
                self.home_open = false;
                cx.notify();
                cx.stop_propagation();
            }
            return;
        }
        if k.key == "escape" {
            if self.gesture.is_some() {
                self.cancel_drag();
            } else {
                self.tool = Tool::Select;
                self.selected = None;
                self.tab_menu = None;
                self.add_menu = None;
                self.home_open = false;
            }
        } else if self.gesture.is_some() {
            return;
        } else {
            let plain = !k.modifiers.platform
                && !k.modifiers.control
                && !k.modifiers.alt
                && !k.modifiers.shift;
            match (k.modifiers.platform, k.key.as_str()) {
                (true, "v") => {
                    if let Err(e) = self.paste(window, cx) {
                        self.report(format!("Cannot paste image: {e:#}"))
                    }
                }
                (true, "0") => {
                    let v = viewport(window);
                    self.book
                        .current_mut()
                        .expect("an open workspace")
                        .camera
                        .zoom_at(1., v.center(), v.origin);
                    self.save();
                }
                (true, "d") => self.duplicate(),
                (false, key) if plain => {
                    if let Some(tool) = Tool::from_key(key) {
                        self.tool = tool;
                    } else {
                        match key {
                            "delete" | "backspace" => self.delete(),
                            "space" => self.space = true,
                            _ => return,
                        }
                    }
                }
                _ => return,
            }
        }
        cx.stop_propagation();
        cx.notify();
    }
}

fn sync_editor_theme(window: &Window, cx: &mut App) {
    let t = theme(window.appearance());
    let colors = &mut gpui_component::Theme::global_mut(cx).colors;
    colors.background = t.canvas;
    colors.muted_foreground = t.text_muted;
    colors.border = t.toolbar_border;
    colors.foreground = t.text;
    colors.caret = t.text;
    colors.selection = t.selection_fill.opacity(t.selection_fill_opacity);
}

actions!(thinky, [Quit]);
fn main() -> anyhow::Result<()> {
    let root = dirs::data_dir()
        .ok_or_else(|| anyhow::anyhow!("no application data directory"))?
        .join("thinky");
    let (store, book) = Store::open(root)?;
    Application::new().with_assets(Icons).run(move |cx| {
        gpui_component::init(cx);
        cx.bind_keys([KeyBinding::new("cmd-q", Quit, None)]);
        cx.on_action(|_: &Quit, cx| cx.quit());
        cx.on_window_closed(|cx| {
            if cx.windows().is_empty() {
                cx.quit()
            }
        })
        .detach();
        let bounds = Bounds::centered(None, size(px(1040.), px(700.)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                window_min_size: Some(size(px(420.), px(270.))),
                titlebar: Some(TitlebarOptions {
                    title: Some("Thinky".into()),
                    appears_transparent: true,
                    traffic_light_position: Some(pos(14., 14.)),
                }),
                ..Default::default()
            },
            |window, cx| {
                sync_editor_theme(window, cx);
                let view = cx.new(|cx| Thinky::new(store, book, window, cx));
                cx.new(|cx| Root::new(view, window, cx))
            },
        )
        .expect("open Thinky window");
        cx.activate(true);
    });
    Ok(())
}
