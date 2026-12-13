use crate::{model::*, theme::Theme};
use gpui::{prelude::*, *};
use std::borrow::Cow;

pub const INSET: f32 = 7.;
pub const TAB_HEIGHT: f32 = 39.;
pub const TAB_LABEL_SIZE: f32 = 12.5;
pub const TAB_GAP: f32 = 4.;
pub const RADIUS: f32 = 10.;
pub fn viewport(window: &Window) -> Rect {
    let s = window.viewport_size();
    Rect::new(
        pos(INSET, TAB_HEIGHT),
        size(s.width - px(2. * INSET), s.height - px(TAB_HEIGHT + INSET)),
    )
}
pub fn inside(r: Rect, p: Pos) -> bool {
    if !r.contains(&p) {
        return false;
    }
    let radius = px(RADIUS);
    let center = point(
        p.x.clamp(r.left() + radius, r.right() - radius),
        p.y.clamp(r.top() + radius, r.bottom() - radius),
    );
    (p - center).magnitude() <= f64::from(RADIUS)
}
// GPUI content masks are rectangular. Cover only the four corner cutouts.
pub fn corners(color: Hsla) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |b, _, window, _| {
            let mut shape = PathBuilder::fill();
            for (corner, x, y) in [
                (b.origin, 1., 1.),
                (b.top_right(), -1., 1.),
                (b.bottom_left(), 1., -1.),
                (b.bottom_right(), -1., -1.),
            ] {
                let r = RADIUS;
                shape.move_to(corner);
                shape.line_to(corner + pos(x * r, 0.));
                shape.cubic_bezier_to(
                    corner + pos(0., y * r),
                    corner + pos(x * r * 0.448, 0.),
                    corner + pos(0., y * r * 0.448),
                );
                shape.close();
            }
            if let Ok(path) = shape.build() {
                window.paint_path(path, color);
            }
        },
    )
    .absolute()
    .size_full()
}
pub fn canvas_surface(t: &'static Theme) -> Div {
    div()
        .relative()
        .flex_1()
        .overflow_hidden()
        .bg(t.canvas)
        .rounded(px(RADIUS))
        .shadow(vec![BoxShadow {
            color: t.toolbar_shadow.opacity(0.055),
            offset: pos(0., 2.),
            blur_radius: px(3.),
            spread_radius: px(0.),
        }])
}
pub fn placed(r: Rect) -> Div {
    div()
        .absolute()
        .left(r.left())
        .top(r.top())
        .w(r.size.width)
        .h(r.size.height)
}
pub fn surface(t: &'static Theme) -> Div {
    div()
        .occlude()
        .rounded(px(11.))
        .bg(t.toolbar_surface)
        .border_1()
        .border_color(t.toolbar_border)
        .shadow(vec![BoxShadow {
            color: t.toolbar_shadow.opacity(t.toolbar_shadow_opacity),
            offset: pos(0., 2.),
            blur_radius: px(7.),
            spread_radius: px(0.),
        }])
}
pub fn button(
    id: &'static str,
    label: &'static str,
    shortcut: Option<&'static str>,
    active: bool,
    t: &'static Theme,
) -> Stateful<Div> {
    let ink = if active {
        t.tool_active_foreground
    } else if id == "delete" {
        t.danger
    } else {
        t.text
    };
    div()
        .id(id)
        .debug_selector(|| id.to_string())
        .size(px(32.))
        .rounded(px(7.))
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .when(active, |s| s.bg(t.tool_active_surface))
        .when(!active, |s| {
            s.hover(|s| s.bg(t.toolbar_hover))
                .active(|s| s.bg(t.toolbar_pressed))
        })
        .tooltip(move |_, cx| cx.new(|_| Tip(label, shortcut, t)).into())
        .child(svg().path(id).size(px(18.)).text_color(ink))
}
pub fn overview_button(active: bool, t: &'static Theme) -> Stateful<Div> {
    div()
        .id("overview")
        .debug_selector(|| "overview".into())
        .flex_none()
        .size(px(28.))
        .rounded(px(5.))
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .when(active, |s| s.bg(t.workspace_active_surface))
        .hover(|s| s.bg(t.workspace_hover))
        .active(|s| s.bg(t.workspace_active_surface))
        .tooltip(move |_, cx| cx.new(|_| Tip("Workspace overview", None, t)).into())
        .child(svg().path("overview").size(px(16.)).text_color(if active {
            t.chrome_text
        } else {
            t.workspace_inactive
        }))
}
pub fn menu_item(id: &'static str, label: &'static str, t: &'static Theme) -> Stateful<Div> {
    div()
        .id(id)
        .debug_selector(move || id.into())
        .w_full()
        .px(px(9.))
        .py(px(6.))
        .rounded(px(5.))
        .text_size(px(13.))
        .text_color(t.chrome_text)
        .cursor_pointer()
        .hover(|s| s.bg(t.toolbar_hover))
        .child(label)
}
pub fn new_workspace_button(t: &'static Theme) -> Stateful<Div> {
    div()
        .id("plus")
        .debug_selector(|| "plus".into())
        .flex_none()
        .size(px(24.))
        .rounded(px(5.))
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .hover(|s| s.bg(t.workspace_hover))
        .active(|s| s.bg(t.workspace_active_surface))
        .tooltip(move |_, cx| cx.new(|_| Tip("New or open workspace", None, t)).into())
        .child(
            svg()
                .path("plus")
                .size(px(13.))
                .text_color(t.workspace_inactive),
        )
}
pub(super) struct Tip(
    pub(super) &'static str,
    pub(super) Option<&'static str>,
    pub(super) &'static Theme,
);
impl Render for Tip {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let mut tip = surface(self.2)
            .flex()
            .items_center()
            .gap(px(8.))
            .px(px(8.))
            .py(px(4.))
            .text_size(px(12.))
            .text_color(self.2.text)
            .child(self.0);
        if let Some(shortcut) = self.1 {
            tip = tip.child(
                div()
                    .h(px(17.))
                    .min_w(px(19.))
                    .px(px(4.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(px(4.))
                    .border_1()
                    .border_color(self.2.canvas_border)
                    .bg(self.2.toolbar_hover)
                    .text_size(px(10.5))
                    .text_color(self.2.text_muted)
                    .child(shortcut),
            );
        }
        tip
    }
}
pub struct Icons;
impl AssetSource for Icons {
    fn load(&self, name: &str) -> anyhow::Result<Option<Cow<'static, [u8]>>> {
        let d = match name {
            "folder" => "M2 6h7l2 3h11v11H2z",
            "folder-plus" => "M2 6h7l2 3h11v11H2z M9 15h6 M12 12v6",
            "new" => "M5 3h9l5 5v13H5z M14 3v5h5 M9 14h6 M12 11v6",
            "overview" => "M5 5h14 M4 9h16v10H4z",
            "close" => "M6 6l12 12 M18 6L6 18",
            "select" => "M5 3l14 9-7 1.5-3.5 6z",
            "pan" => {
                "M7 12V7a1.5 1.5 0 013 0v4-7a1.5 1.5 0 013 0v7-6a1.5 1.5 0 013 0v6-4a1.5 1.5 0 013 0v7c0 4-2 7-6 7-3 0-4-1-6-4l-3-4c-1.5-2 .4-3.5 2-2z"
            }
            "rectangle" => "M5 4h14q1 0 1 1v14q0 1-1 1H5q-1 0-1-1V5q0-1 1-1z",
            "arrow" => "M3 19c7 0 5-14 13-14h4 M16 2l4 3-4 4",
            "text" => "M4 7V4h16v3 M12 4v16 M8 20h8",
            "rail-handle" => "M5 4h14q2 0 2 2v12q0 2-2 2H5q-2 0-2-2V6q0-2 2-2z M15 4v16",
            "duplicate" => "M8 8h12v12H8z M5 16H4V4h12v1",
            "delete" => "M4 6h16 M9 6V3h6v3 M6 6l1 15h10l1-15 M10 10v7 M14 10v7",
            "plus" => "M12 5v14 M5 12h14",
            _ => return Ok(None),
        };
        Ok(Some(format!(r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24"><path d="{d}" fill="none" stroke="black" stroke-width="1.65" stroke-linecap="round" stroke-linejoin="round"/></svg>"#).into_bytes().into()))
    }
    fn list(&self, _: &str) -> anyhow::Result<Vec<SharedString>> {
        Ok(Vec::new())
    }
}
