use super::*;
use crate::chrome::surface;
use gpui_component::input::Input;

const TAB_KEYS: [&str; 7] = [
    "tab-0", "tab-1", "tab-2", "tab-3", "tab-4", "tab-5", "tab-many",
];
const CLOSE_KEYS: [&str; 7] = [
    "tab-close-0",
    "tab-close-1",
    "tab-close-2",
    "tab-close-3",
    "tab-close-4",
    "tab-close-5",
    "tab-close-many",
];
const SAVED_KEYS: [&str; 7] = [
    "saved-0",
    "saved-1",
    "saved-2",
    "saved-3",
    "saved-4",
    "saved-5",
    "saved-many",
];
fn indexed(keys: &[&'static str], i: usize) -> &'static str {
    keys.get(i).copied().unwrap_or(keys[keys.len() - 1])
}
fn overview_action(
    id: &'static str,
    name: &'static str,
    icon: &'static str,
    hint: Option<String>,
    t: &'static theme::Theme,
) -> Stateful<Div> {
    let mut row = div()
        .id(id)
        .debug_selector(move || id.into())
        .h(px(36.))
        .w_full()
        .px(px(11.))
        .gap(px(12.))
        .rounded(px(5.))
        .flex()
        .items_center()
        .cursor_pointer()
        .hover(|s| s.bg(t.workspace_hover))
        .active(|s| s.bg(t.workspace_active_surface))
        .child(
            svg()
                .path(icon)
                .size(px(19.))
                .text_color(t.workspace_inactive),
        )
        .child(
            div()
                .flex_1()
                .text_size(px(14.))
                .text_color(t.chrome_text)
                .child(name),
        );
    if let Some(hint) = hint {
        row = row.child(
            div()
                .text_size(px(12.))
                .text_color(t.text_muted)
                .child(hint),
        );
    }
    row
}
fn close_tab_button(index: usize, t: &'static theme::Theme) -> Stateful<Div> {
    let key = indexed(&CLOSE_KEYS, index);
    div()
        .id(("tab-close", index))
        .debug_selector(move || key.into())
        .flex_none()
        .size(px(20.))
        .h(px(21.))
        .rounded(px(4.))
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .hover(|s| s.bg(t.workspace_hover))
        .active(|s| s.bg(t.workspace_active_surface))
        .tooltip(move |_, cx| {
            cx.new(|_| crate::chrome::Tip("Close workspace", None, t))
                .into()
        })
        .child(
            svg()
                .path("close")
                .size(px(11.))
                .text_color(t.workspace_inactive),
        )
}

impl Thinky {
    fn strip(&self, t: &'static theme::Theme, window: &Window, cx: &mut Context<Self>) -> Div {
        let mut tabs = div()
            .id("tabs")
            .track_scroll(&self.tabs)
            .overflow_x_scroll()
            .flex()
            .items_center()
            .gap(px(TAB_GAP))
            .max_w(window.viewport_size().width - px(160.));
        for (i, w) in self.book.workspaces.iter().filter(|w| w.open).enumerate() {
            let id = w.id;
            let active = self.book.active == Some(id);
            let mut tab = div()
                .id(("tab", i))
                .flex_none()
                .w(px(136.))
                .h(px(28.))
                .pl(px(8.))
                .pr(px(3.))
                .flex()
                .items_center()
                .gap(px(5.))
                .rounded(px(6.))
                .text_size(px(TAB_LABEL_SIZE))
                .text_color(t.chrome_text)
                .when(active, |s| s.bg(t.workspace_active_surface))
                .hover(|s| s.bg(t.workspace_hover))
                .child(
                    svg()
                        .path("folder")
                        .size(px(13.))
                        .flex_none()
                        .text_color(t.workspace_inactive),
                );
            if let Some(Editor {
                field: Field::Name,
                id: edit,
                input,
            }) = &self.editor
                && *edit == id
            {
                tab = tab
                    .child(
                        div().flex_1().min_w_0().child(
                            Input::new(input)
                                .appearance(false)
                                .text_size(px(TAB_LABEL_SIZE))
                                .p_0(),
                        ),
                    )
                    .child(close_tab_button(i, t).on_click(cx.listener(
                        move |this, _, win, cx| {
                            this.close_workspace(id, win, cx);
                            cx.stop_propagation();
                        },
                    )));
            } else {
                let key = indexed(&TAB_KEYS, i);
                tab = tab
                    .child(
                        div()
                            .id(("tab-name", i))
                            .debug_selector(move || key.into())
                            .flex_1()
                            .min_w_0()
                            .h_full()
                            .flex()
                            .items_center()
                            .truncate()
                            .cursor_pointer()
                            .child(w.name.clone())
                            .on_click(cx.listener(move |this, e: &ClickEvent, win, cx| {
                                if e.click_count() == 2 {
                                    this.start_rename(id, win, cx);
                                } else {
                                    this.switch(id, win, cx);
                                }
                            }))
                            .on_mouse_down(
                                MouseButton::Right,
                                cx.listener(move |this, e: &MouseDownEvent, _, cx| {
                                    this.tab_menu = Some((id, e.position));
                                    this.add_menu = None;
                                    cx.stop_propagation();
                                    cx.notify();
                                }),
                            ),
                    )
                    .child(close_tab_button(i, t).on_click(cx.listener(
                        move |this, _, win, cx| {
                            this.close_workspace(id, win, cx);
                            cx.stop_propagation();
                        },
                    )));
            }
            tabs = tabs.child(tab);
        }
        div()
            .flex_none()
            .h(px(TAB_HEIGHT))
            .pl(px(72.))
            .flex()
            .items_center()
            .gap(px(TAB_GAP))
            .child(
                overview_button(self.book.active.is_none(), t)
                    .on_click(cx.listener(|this, _, win, cx| this.home(win, cx))),
            )
            .child(tabs)
            .child(
                new_workspace_button(t).on_click(cx.listener(|this, e: &ClickEvent, _, cx| {
                    this.tab_menu = None;
                    this.add_menu = Some(e.position());
                    cx.stop_propagation();
                    cx.notify();
                })),
            )
    }
    fn contextual(
        &self,
        v: Rect,
        selected: Rect,
        t: &'static theme::Theme,
        cx: &mut Context<Self>,
    ) -> Div {
        let visible = Rect::new(Pos::default(), v.size);
        let s = selected.intersect(&visible);
        let object = self.selected.and_then(|id| self.doc().object(id)).is_some();
        let bar = size(px(if object { 80. } else { 42. }), px(42.));
        let x = (s.center().x - bar.width / 2.).clamp(px(5.), v.size.width - bar.width - px(5.));
        let high = s.top() - bar.height - px(9.);
        let low = s.bottom() + px(9.);
        let y = if high >= px(5.) { high } else { low };
        let limit = v.size.height - bar.height - px(5.);
        let mut r = Rect::new(point(x, y.clamp(px(5.), limit)), bar);
        let rail = self.rail.bounds(v);
        if rail.intersects(&r) {
            for p in [
                point(x, low.clamp(px(5.), limit)),
                point((rail.left() - bar.width - px(8.)).max(px(5.)), r.top()),
                point(x, (rail.bottom() + px(8.)).min(limit)),
            ] {
                let candidate = Rect::new(p, bar);
                if !rail.intersects(&candidate) {
                    r = candidate;
                    break;
                }
            }
        }
        surface(t)
            .absolute()
            .left(r.left())
            .top(r.top())
            .w(bar.width)
            .h(bar.height)
            .flex()
            .items_center()
            .justify_center()
            .gap(px(3.))
            .when(object, |s| {
                s.child(
                    button("duplicate", "Duplicate selection", Some("⌘D"), false, t).on_click(
                        cx.listener(|this, _, _, cx| {
                            this.duplicate();
                            cx.notify();
                        }),
                    ),
                )
            })
            .child(
                button("delete", "Delete selection", Some("⌫"), false, t).on_click(cx.listener(
                    |this, _, _, cx| {
                        this.delete();
                        cx.notify();
                    },
                )),
            )
    }
    fn lines(&self, v: Rect, t: &'static theme::Theme) -> impl IntoElement + use<> {
        let cam = self.camera();
        let mut lines = Vec::new();
        for c in &self.doc().connections {
            if let Some(curve) = Curve::between(self.doc(), c.source, c.target, cam, v.origin) {
                lines.push((
                    curve,
                    if self.selected == Some(c.id) {
                        t.selection
                    } else {
                        t.connection
                    },
                ));
            }
        }
        if let Some(Gesture {
            drag: Drag::Connect { source },
            pointer,
            ..
        }) = &self.gesture
        {
            let curve = if let Some(target) = self.target(*source, *pointer, v) {
                Curve::between(self.doc(), *source, target, cam, v.origin)
            } else {
                let delta = self
                    .doc()
                    .object(source.object)
                    .map(|o| cam.screen(o.bounds.center(), v.origin) - *pointer)
                    .unwrap_or_default();
                Curve::new(
                    self.doc(),
                    *source,
                    *pointer,
                    delta / (delta.magnitude() as f32).max(1.),
                    cam,
                    v.origin,
                )
            };
            if let Some(curve) = curve {
                lines.push((curve, t.selection));
            }
        }
        canvas(
            |_, _, _| (),
            move |_, _, win, _| {
                for (curve, color) in lines {
                    curve.paint(color, win)
                }
            },
        )
        .absolute()
        .size_full()
    }
    fn objects(&self, v: Rect, t: &'static theme::Theme) -> Div {
        let visible = Rect::new(Pos::default(), v.size);
        let mut layer = div().absolute().size_full();
        for o in &self.doc().objects {
            let r = self.camera().project(o.bounds, Pos::default());
            if !visible.intersects(&r) {
                continue;
            }
            let item = match &o.content {
                Content::Rectangle => placed(r)
                    .bg(t.rectangle_fill)
                    .border_1()
                    .border_color(t.rectangle_stroke),
                Content::Text { text } => {
                    let body = placed(r)
                        .text_size(px(16. * self.camera().zoom))
                        .line_height(px(22. * self.camera().zoom))
                        .whitespace_nowrap();
                    if self.editor.as_ref().is_some_and(|e| e.id == o.id) {
                        body
                    } else {
                        body.child(text.clone())
                    }
                }
                Content::Image { asset } => {
                    placed(r).child(img(self.store.asset(*asset)).size_full())
                }
            };
            layer = layer.child(item);
            if self.selected == Some(o.id) {
                layer = layer.child(placed(r).border_1().border_color(t.selection));
            }
        }
        layer
    }
    // Window-level tracking keeps the single active gesture alive across chrome and viewport edges.
    fn tracker(&self, cx: &Context<Self>) -> impl IntoElement + use<> {
        let entity = cx.weak_entity();
        canvas(
            |_, _, _| (),
            move |_, _, win, _| {
                let view = entity.clone();
                win.on_mouse_event(move |e: &MouseMoveEvent, phase, win, cx| {
                    if phase == DispatchPhase::Capture {
                        view.update(cx, |this, cx| {
                            if this.gesture.is_some() {
                                this.drag_to(e.position, viewport(win));
                                cx.notify();
                            }
                        })
                        .ok();
                    }
                });
                win.on_mouse_event(move |e: &MouseUpEvent, phase, win, cx| {
                    if phase == DispatchPhase::Capture && e.button == MouseButton::Left {
                        entity
                            .update(cx, |this, cx| {
                                if this.gesture.is_some() {
                                    this.release(e.position, viewport(win));
                                    cx.stop_propagation();
                                    cx.notify();
                                }
                            })
                            .ok();
                    }
                });
            },
        )
        .absolute()
        .size_full()
    }
    fn workspace_canvas(&self, v: Rect, t: &'static theme::Theme, cx: &mut Context<Self>) -> Div {
        let cam = self.camera();
        let mut world = div()
            .absolute()
            .size_full()
            .on_mouse_down(MouseButton::Left, cx.listener(Self::down))
            .on_scroll_wheel(cx.listener(Self::scroll))
            .child(self.lines(v, t))
            .child(self.objects(v, t));
        if self.tool == Tool::Text {
            world = world.cursor_text();
        }
        if self.space || self.tool == Tool::Pan {
            world = world.cursor(CursorStyle::OpenHand);
        }
        if !self.space && matches!(self.tool, Tool::Rectangle | Tool::Arrow) {
            world = world.cursor_crosshair();
        }
        if let Some(Gesture {
            drag: Drag::Rectangle { start },
            pointer,
            ..
        }) = &self.gesture
        {
            let r = cam.project(self.rectangle(*start, *pointer, v), Pos::default());
            world = world.child(placed(r).border_1().border_color(t.selection));
        }
        let mut canvas = canvas_surface(t).child(world).children(self.inline_input());
        if self.gesture.is_none()
            && self.editor.is_none()
            && let Some(o) = self.selected.and_then(|id| self.doc().object(id))
        {
            let r = cam.project(o.bounds, Pos::default());
            if r.intersects(&Rect::new(Pos::default(), v.size)) {
                if self.tool == Tool::Select && !self.space {
                    let source = Anchor {
                        object: o.id,
                        edge: Edge::Right,
                        offset: 0.5,
                    };
                    canvas = canvas.child(
                        div()
                            .absolute()
                            .left(r.right() - px(6.))
                            .top(r.center().y - px(6.))
                            .size(px(12.))
                            .flex()
                            .items_center()
                            .justify_center()
                            .cursor_crosshair()
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(move |this, e: &MouseDownEvent, win, cx| {
                                    if inside(viewport(win), e.position) {
                                        this.start_arrow(source, e.position);
                                        cx.stop_propagation();
                                        cx.notify();
                                    }
                                }),
                            )
                            .child(
                                div()
                                    .size(px(7.))
                                    .rounded_full()
                                    .bg(t.canvas)
                                    .border_1()
                                    .border_color(t.selection),
                            ),
                    );
                }
                canvas = canvas.child(self.contextual(v, r, t, cx));
            }
        }
        if self.gesture.is_none()
            && let Some(id) = self.selected
            && let Some(edge) = self.doc().connections.iter().find(|c| c.id == id)
            && let Some(curve) =
                Curve::between(self.doc(), edge.source, edge.target, cam, Pos::default())
            && let Some(p) = curve.visible_anchor(Rect::new(Pos::default(), v.size))
        {
            canvas = canvas.child(self.contextual(v, Rect::new(p, size(px(1.), px(1.))), t, cx));
        }
        canvas = canvas.child(self.tool_rail(v, t, cx));
        if let Some(message) = &self.error {
            canvas = canvas.child(
                surface(t)
                    .absolute()
                    .bottom(px(12.))
                    .left(px(12.))
                    .p(px(8.))
                    .text_color(t.danger)
                    .text_size(px(12.))
                    .child(message.clone()),
            );
        }
        canvas
    }
    fn overview(&self, v: Rect, t: &'static theme::Theme, cx: &mut Context<Self>) -> Div {
        let top = ((f32::from(v.size.height) - 12.) * 0.19).max(12.);
        let saved = self.book.workspaces.len();
        let mut group = div()
            .w_full()
            .max_w(px(370.))
            .flex()
            .flex_col()
            .child(
                div()
                    .ml(px(10.))
                    .mb(px(22.))
                    .text_size(px(30.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(t.text)
                    .child("thinky"),
            )
            .child(
                overview_action(
                    "overview-open",
                    "Open workspace",
                    "folder-plus",
                    (saved > 0).then(|| format!("{saved} saved")),
                    t,
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    this.home_open = !this.home_open;
                    this.add_menu = None;
                    cx.notify();
                })),
            )
            .child(
                overview_action("overview-new", "New workspace", "new", None, t)
                    .on_click(cx.listener(|this, _, win, cx| this.new_workspace(win, cx))),
            );
        if self.home_open {
            group = group.child(self.saved_workspaces(t, cx));
        }
        canvas_surface(t).child(
            div()
                .absolute()
                .size_full()
                .flex()
                .flex_col()
                .items_center()
                .px(px(16.))
                .pt(px(top))
                .child(group),
        )
    }
    fn saved_workspaces(&self, t: &'static theme::Theme, cx: &mut Context<Self>) -> Stateful<Div> {
        let mut list = div()
            .id("saved-list")
            .mt(px(10.))
            .w_full()
            .max_h(px(230.))
            .overflow_y_scroll()
            .flex()
            .flex_col()
            .gap(px(1.));
        if self.book.workspaces.is_empty() {
            return list.child(
                div()
                    .px(px(11.))
                    .py(px(7.))
                    .text_size(px(12.))
                    .text_color(t.text_muted)
                    .child("No saved workspaces"),
            );
        }
        for (i, w) in self.book.workspaces.iter().enumerate() {
            let id = w.id;
            let key = indexed(&SAVED_KEYS, i);
            let status = if w.open { "Open tab" } else { "Saved" };
            list = list.child(
                div()
                    .id(("saved", i))
                    .debug_selector(move || key.into())
                    .w_full()
                    .h(px(32.))
                    .px(px(11.))
                    .gap(px(9.))
                    .rounded(px(5.))
                    .flex()
                    .items_center()
                    .cursor_pointer()
                    .hover(|s| s.bg(t.workspace_hover))
                    .active(|s| s.bg(t.workspace_active_surface))
                    .child(
                        svg()
                            .path("folder")
                            .size(px(13.))
                            .flex_none()
                            .text_color(t.workspace_inactive),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .truncate()
                            .text_size(px(13.))
                            .text_color(t.chrome_text)
                            .child(w.name.clone()),
                    )
                    .child(
                        div()
                            .text_size(px(11.))
                            .text_color(t.workspace_inactive)
                            .child(status),
                    )
                    .on_click(
                        cx.listener(move |this, _, win, cx| this.open_workspace(id, win, cx)),
                    ),
            );
        }
        list
    }
}
impl Render for Thinky {
    fn render(&mut self, win: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = theme(win.appearance());
        let v = viewport(win);
        let mut canvas = if self.book.active.is_some() {
            self.workspace_canvas(v, t, cx)
        } else {
            self.overview(v, t, cx)
        };
        canvas = canvas.child(corners(t.window_surface)).child(
            div()
                .absolute()
                .inset_0()
                .rounded(px(RADIUS))
                .border_1()
                .border_color(t.canvas_border),
        );
        let mut root = div()
            .relative()
            .size_full()
            .flex()
            .flex_col()
            .bg(t.window_surface)
            .px(px(INSET))
            .pb(px(INSET))
            .text_color(t.text)
            .font_family(".SystemUIFont")
            .track_focus(&self.focus)
            .on_key_down(cx.listener(Self::key))
            .on_key_up(cx.listener(|this, e: &KeyUpEvent, _, cx| {
                if e.keystroke.key == "space" {
                    this.space = false;
                    cx.notify();
                }
            }))
            .child(self.strip(t, win, cx))
            .child(canvas);
        if let Some((id, p)) = self.tab_menu {
            root = root.child(
                surface(t)
                    .absolute()
                    .left(p.x.min(win.viewport_size().width - px(180.)))
                    .top(p.y + px(3.))
                    .w(px(176.))
                    .p(px(4.))
                    .on_mouse_down_out(cx.listener(|this, _, _, cx| {
                        this.tab_menu = None;
                        cx.notify();
                    }))
                    .child(menu_item("rename", "Rename workspace…", t).on_click(
                        cx.listener(move |this, _, win, cx| this.start_rename(id, win, cx)),
                    )),
            );
        }
        if let Some(p) = self.add_menu {
            root =
                root.child(
                    surface(t)
                        .absolute()
                        .left(p.x.min(win.viewport_size().width - px(180.)))
                        .top(p.y + px(3.))
                        .w(px(176.))
                        .p(px(4.))
                        .on_mouse_down_out(cx.listener(|this, _, _, cx| {
                            this.add_menu = None;
                            cx.notify();
                        }))
                        .child(menu_item("new-workspace", "New workspace", t).on_click(
                            cx.listener(|this, _, win, cx| {
                                this.add_menu = None;
                                this.new_workspace(win, cx);
                            }),
                        ))
                        .child(menu_item("open-workspace", "Open workspace…", t).on_click(
                            cx.listener(|this, _, win, cx| {
                                this.add_menu = None;
                                this.home(win, cx);
                                this.home_open = true;
                                this.save();
                                cx.notify();
                            }),
                        )),
                );
        }
        root.child(self.tracker(cx))
    }
}
