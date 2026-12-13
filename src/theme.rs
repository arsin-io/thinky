use gpui::{Hsla, WindowAppearance};
use serde::Deserialize;
use std::sync::LazyLock;

#[derive(Deserialize)]
pub struct Theme {
    pub canvas: Hsla,
    pub window_surface: Hsla,
    pub chrome_text: Hsla,
    pub workspace_hover: Hsla,
    pub canvas_border: Hsla,
    pub text: Hsla,
    pub text_muted: Hsla,
    pub workspace_inactive: Hsla,
    pub toolbar_surface: Hsla,
    pub toolbar_border: Hsla,
    pub toolbar_hover: Hsla,
    pub toolbar_pressed: Hsla,
    pub toolbar_shadow: Hsla,
    pub toolbar_shadow_opacity: f32,
    pub selection: Hsla,
    pub connection: Hsla,
    pub selection_fill: Hsla,
    pub selection_fill_opacity: f32,
    pub tool_active_surface: Hsla,
    pub tool_active_foreground: Hsla,
    pub danger: Hsla,
    pub rectangle_fill: Hsla,
    pub rectangle_stroke: Hsla,
    pub workspace_active_surface: Hsla,
}

fn load(json: &str) -> Theme {
    #[derive(Deserialize)]
    struct File {
        ui: Theme,
    }
    serde_json::from_str::<File>(json)
        .expect("invalid embedded Tangere theme")
        .ui
}

pub fn theme(appearance: WindowAppearance) -> &'static Theme {
    static LIGHT: LazyLock<Theme> =
        LazyLock::new(|| load(include_str!("../themes/tangere-light.json")));
    static DARK: LazyLock<Theme> =
        LazyLock::new(|| load(include_str!("../themes/tangere-dark.json")));
    match appearance {
        WindowAppearance::Dark | WindowAppearance::VibrantDark => &DARK,
        WindowAppearance::Light | WindowAppearance::VibrantLight => &LIGHT,
    }
}
