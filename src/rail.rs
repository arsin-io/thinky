use super::*;

const BUTTON: f32 = 36.;
const PAD: f32 = 4.; // Includes the one-pixel outline.
const WIDTH: f32 = BUTTON + 2. * PAD;
const GAP: f32 = 2.;
const DIVIDER: f32 = 8.;
const MARGIN: f32 = 10.;

#[derive(Default)]
pub(super) struct ToolRail {
    pub(super) collapsed: bool,
    pub(super) position: Option<Pos>,
}

impl ToolRail {
    pub(super) fn bounds(&self, v: Rect) -> Rect {
        let groups = Tool::GROUPS.len() as f32;
        let tools = Tool::GROUPS.iter().map(|group| group.len()).sum::<usize>() as f32;
        let full_height = WIDTH + tools * (BUTTON + GAP) + groups * (DIVIDER + GAP);
        let height = if self.collapsed {
            px(WIDTH)
        } else {
            px(full_height).min(v.size.height - px(2. * MARGIN))
        };
        let min = pos(MARGIN, MARGIN);
        let max = point(
            v.size.width - px(WIDTH + MARGIN),
            v.size.height - height - px(MARGIN),
        );
        let origin = self
            .position
            .unwrap_or(point(max.x, min.y))
            .max(&min)
            .min(&max);
        Rect::new(origin, size(px(WIDTH), height))
    }
    pub(super) fn move_to(&mut self, p: Pos, v: Rect) {
        self.position = Some(p);
        self.position = Some(self.bounds(v).origin);
    }
    pub(super) fn toggle(&mut self, v: Rect) {
        let origin = self.bounds(v).origin;
        self.collapsed = !self.collapsed;
        self.move_to(origin, v);
    }
}

fn rail_button(
    icon: &'static str,
    label: &'static str,
    shortcut: Option<&'static str>,
    selected: bool,
    t: &'static theme::Theme,
) -> Stateful<Div> {
    div()
        .id(icon)
        .debug_selector(|| icon.into())
        .w(px(BUTTON))
        .h(px(BUTTON))
        .rounded(px(7.))
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .when(selected, |s| s.bg(t.toolbar_pressed))
        .when(!selected, |s| s.hover(|s| s.bg(t.toolbar_hover)))
        .active(|s| s.bg(t.toolbar_pressed))
        .tooltip(move |_, cx| cx.new(|_| chrome::Tip(label, shortcut, t)).into())
        .child(svg().path(icon).size(px(18.)).text_color(t.chrome_text))
}

impl Thinky {
    pub(super) fn tool_rail(
        &self,
        v: Rect,
        t: &'static theme::Theme,
        cx: &mut Context<Self>,
    ) -> Div {
        let bounds = self.rail.bounds(v);
        let hint = if self.rail.collapsed {
            "Expand tools · drag to move"
        } else {
            "Collapse tools · drag to move"
        };
        let handle = rail_button("rail-handle", hint, None, false, t)
            .flex_none()
            .cursor(CursorStyle::OpenHand)
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, e: &MouseDownEvent, _, cx| {
                    if this.gesture.is_none() {
                        this.begin(
                            Drag::Rail {
                                origin: bounds.origin,
                                dragged: false,
                            },
                            e.position,
                        );
                        cx.notify();
                    }
                    cx.stop_propagation();
                }),
            );
        let mut rail = placed(bounds)
            .debug_selector(|| "tool-rail".into())
            .occlude()
            .flex()
            .flex_col()
            .items_center()
            .rounded(px(12.))
            .border_1()
            .border_color(t.canvas_border)
            .bg(t.window_surface)
            .p(px(PAD - 1.))
            .gap(px(GAP))
            .child(handle);
        if !self.rail.collapsed {
            for &group in Tool::GROUPS {
                rail = rail.child(
                    div()
                        .flex_none()
                        .w_full()
                        .h(px(DIVIDER))
                        .flex()
                        .items_center()
                        .child(div().w_full().h(px(1.)).bg(t.canvas_border)),
                );
                for &tool in group {
                    rail = rail.child(
                        rail_button(
                            tool.icon(),
                            tool.label(),
                            Some(tool.shortcut()),
                            tool == self.tool,
                            t,
                        )
                        .on_click(cx.listener(move |this, _, win, cx| {
                            this.finish_edit(cx);
                            this.focus.focus(win);
                            this.tool = tool;
                            cx.notify();
                        })),
                    );
                }
            }
        }
        rail
    }
}
