use crate::{Thinky, model::*, store::Store};
use gpui::{Modifiers, MouseButton, TestAppContext, VisualTestContext, prelude::*};
use gpui_component::Root;

fn click(cx: &mut VisualTestContext, name: &'static str) {
    let p = cx
        .debug_bounds(name)
        .unwrap_or_else(|| panic!("missing {name} control"))
        .center();
    cx.simulate_click(p, Modifiers::none());
}
fn drag(cx: &mut VisualTestContext, a: Pos, b: Pos) {
    cx.simulate_mouse_down(a, MouseButton::Left, Modifiers::none());
    cx.simulate_mouse_move(b, MouseButton::Left, Modifiers::none());
    cx.simulate_mouse_up(b, MouseButton::Left, Modifiers::none());
}

fn window(
    cx: &mut TestAppContext,
) -> (
    tempfile::TempDir,
    gpui::Entity<Thinky>,
    &mut VisualTestContext,
) {
    open_window(cx, true)
}
fn overview_window(
    cx: &mut TestAppContext,
) -> (
    tempfile::TempDir,
    gpui::Entity<Thinky>,
    &mut VisualTestContext,
) {
    open_window(cx, false)
}
fn open_window(
    cx: &mut TestAppContext,
    seed: bool,
) -> (
    tempfile::TempDir,
    gpui::Entity<Thinky>,
    &mut VisualTestContext,
) {
    let temp = tempfile::tempdir().unwrap();
    let (store, mut book) = Store::open(temp.path().into()).unwrap();
    if seed {
        let workspace = Workspace::default();
        book.active = Some(workspace.id);
        book.workspaces.push(workspace);
        store.save(&book).unwrap();
    }
    cx.update(gpui_component::init);
    let mut view = None;
    let (_, cx) = cx.add_window_view(|win, cx| {
        let canvas = cx.new(|cx| Thinky::new(store, book, win, cx));
        view = Some(canvas.clone());
        Root::new(canvas, win, cx)
    });
    let view = view.unwrap();
    cx.run_until_parked();
    (temp, view, cx)
}
#[gpui::test]
fn draw_beside_rail_and_edit_text(cx: &mut TestAppContext) {
    let (_dir, view, cx) = window(cx);
    click(cx, "rectangle");
    drag(cx, pos(110., 150.), pos(210., 240.));
    cx.update(|_, cx| {
        let t = view.read(cx);
        assert_eq!(t.doc().objects.len(), 1);
        assert_eq!(t.doc().objects[0].bounds.origin, pos(103., 111.));
        assert_eq!(t.camera().origin, Pos::default());
    });
    click(cx, "duplicate");
    click(cx, "delete");
    click(cx, "rail-handle");
    cx.update(|_, cx| assert!(view.read(cx).rail.collapsed));
    drag(cx, pos(320., 180.), pos(380., 227.));
    click(cx, "rail-handle");
    click(cx, "arrow");
    drag(cx, pos(205., 196.), pos(322., 207.));
    cx.update(|_, cx| assert_eq!(view.read(cx).doc().connections.len(), 1));
    drag(cx, pos(205., 196.), pos(190., 320.));
    cx.update(|_, cx| assert_eq!(view.read(cx).doc().connections.len(), 1));
    click(cx, "text");
    cx.simulate_click(pos(140., 290.), Modifiers::none());
    cx.simulate_input("Spatial notes");
    cx.simulate_keystrokes("backspace");
    cx.update(|_, cx| {
        let t = view.read(cx);
        assert!(t.editor.is_some());
        let Some(crate::model::Object {
            content: Content::Text { text },
            ..
        }) = t.doc().objects.last()
        else {
            panic!("no text object")
        };
        assert_eq!(text, "Spatial note");
        assert_eq!(t.doc().objects.len(), 3);
    });
    click(cx, "plus");
    click(cx, "new-workspace");
    cx.update(|_, cx| {
        let t = view.read(cx);
        assert_eq!(t.book.workspaces.len(), 2);
        assert!(
            t.doc().objects.is_empty()
                && t.doc().connections.is_empty()
                && t.selected.is_none()
                && t.editor.is_none()
        );
    });
}

#[gpui::test]
fn toolbar_shortcuts(cx: &mut TestAppContext) {
    let (_dir, view, cx) = window(cx);
    for (key, tool) in [
        ("h", crate::Tool::Pan),
        ("r", crate::Tool::Rectangle),
        ("a", crate::Tool::Arrow),
        ("t", crate::Tool::Text),
        ("v", crate::Tool::Select),
    ] {
        cx.simulate_keystrokes(key);
        cx.update(|_, cx| assert!(view.read(cx).tool == tool));
    }
    // Platform shortcuts must not be treated as tool shortcuts.
    cx.simulate_keystrokes("cmd-a");
    cx.update(|_, cx| assert!(view.read(cx).tool == crate::Tool::Select));

    cx.simulate_keystrokes("r");
    drag(cx, pos(110., 150.), pos(210., 240.));
    cx.update(|_, cx| {
        assert_eq!(view.read(cx).doc().objects.len(), 1);
        assert!(view.read(cx).selected.is_some());
    });
    cx.simulate_keystrokes("cmd-d");
    cx.update(|_, cx| assert_eq!(view.read(cx).doc().objects.len(), 2));
    cx.simulate_keystrokes("backspace");
    cx.update(|_, cx| {
        let t = view.read(cx);
        assert_eq!(t.doc().objects.len(), 1);
        assert!(t.selected.is_none());
    });
}

#[gpui::test]
fn clipboard_camera_and_workspace_switch(cx: &mut TestAppContext) {
    use gpui::{ClipboardItem, Image, ImageFormat, ScrollDelta, ScrollWheelEvent, px, size};
    let (_dir, view, cx) = window(cx);
    let at = pos(370., 350.);
    let bytes = include_bytes!("../references/toolbar-style.png");
    cx.update(|_, cx| {
        cx.write_to_clipboard(ClipboardItem::new_image(&Image::from_bytes(
            ImageFormat::Png,
            bytes.to_vec(),
        )))
    });
    cx.simulate_mouse_move(at, None, Modifiers::none());
    cx.simulate_keystrokes("cmd-v");
    let original = cx.update(|_, cx| {
        let t = view.read(cx);
        let o = &t.doc().objects[0];
        let Content::Image { asset } = o.content else {
            panic!("expected pasted image")
        };
        assert_eq!(std::fs::read(t.store.asset(asset)).unwrap(), bytes);
        assert_eq!(o.bounds.center(), at - pos(7., 39.));
        assert_eq!(o.bounds.size, size(px(882.), px(146.)));
        o.bounds
    });
    cx.simulate_event(ScrollWheelEvent {
        position: at,
        delta: ScrollDelta::Pixels(pos(0., 34.)),
        modifiers: Modifiers {
            platform: true,
            ..Default::default()
        },
        ..Default::default()
    });
    let cam = cx.update(|_, cx| view.read(cx).camera());
    assert!(cam.zoom > 1.);
    assert!((cam.world(at, pos(7., 39.)) - original.center()).magnitude() < 0.001);
    let delta = pos(63., 29.);
    drag(cx, at, at + delta);
    cx.update(|_, cx| {
        assert!(
            (view.read(cx).doc().objects[0].bounds.origin - original.origin - delta / cam.zoom)
                .magnitude()
                < 0.001
        )
    });
    click(cx, "plus");
    click(cx, "new-workspace");
    click(cx, "tab-0");
    cx.update(|_, cx| {
        let t = view.read(cx);
        assert_eq!(t.doc().objects.len(), 1);
        assert_eq!(t.camera().origin, cam.origin);
        assert_eq!(t.camera().zoom, cam.zoom);
        assert!(t.selected.is_none());
    });
    let tab = cx.debug_bounds("tab-0").unwrap().center();
    cx.simulate_event(gpui::MouseDownEvent {
        position: tab,
        modifiers: Modifiers::none(),
        button: MouseButton::Left,
        click_count: 2,
        first_mouse: false,
    });
    cx.simulate_event(gpui::MouseUpEvent {
        position: tab,
        modifiers: Modifiers::none(),
        button: MouseButton::Left,
        click_count: 2,
    });
    cx.simulate_keystrokes("cmd-a");
    cx.simulate_input("Archive");
    cx.simulate_keystrokes("enter");
    cx.update(|_, cx| assert_eq!(view.read(cx).book.current().unwrap().name, "Archive"));
}

#[gpui::test]
fn rail_click_drag_and_resize(cx: &mut TestAppContext) {
    use gpui::{ScrollDelta, ScrollWheelEvent, px, size};
    let (_dir, view, cx) = window(cx);
    let bounds = |cx: &mut VisualTestContext| cx.debug_bounds("tool-rail").unwrap();
    let handle = |cx: &mut VisualTestContext| cx.debug_bounds("rail-handle").unwrap().center();
    let initial = bounds(cx);
    assert_eq!(initial.size.width, px(44.));
    assert_eq!(
        cx.debug_bounds("select").unwrap().size,
        size(px(36.), px(36.))
    );
    click(cx, "rectangle");
    assert_eq!(bounds(cx), initial);

    let a = handle(cx);
    drag(cx, a, a + pos(2., 1.));
    assert_eq!(
        bounds(cx),
        Rect::new(initial.origin, size(px(44.), px(44.)))
    );
    let b = a + pos(-120., 60.);
    drag(cx, a, b);
    assert_eq!(handle(cx), b);
    assert_eq!(bounds(cx).size.height, px(44.));
    click(cx, "rail-handle");
    assert_eq!(handle(cx), b);
    assert_eq!(bounds(cx).size, initial.size);

    // Crossing the drag threshold and returning to the start is still a drag.
    cx.simulate_mouse_down(b, MouseButton::Left, Modifiers::none());
    cx.simulate_mouse_move(b + pos(12., 0.), MouseButton::Left, Modifiers::none());
    cx.simulate_mouse_up(b, MouseButton::Left, Modifiers::none());
    assert_eq!(bounds(cx).size, initial.size);
    let c = b + pos(-55., 20.);
    drag(cx, b, c);
    assert_eq!(handle(cx), c);

    cx.simulate_event(ScrollWheelEvent {
        position: c,
        delta: ScrollDelta::Pixels(pos(0., 30.)),
        ..Default::default()
    });
    cx.update(|_, cx| {
        let t = view.read(cx);
        assert_eq!(t.camera().origin, Pos::default());
        assert!(t.doc().objects.is_empty());
        assert!(t.tool == crate::Tool::Rectangle);
    });
    cx.simulate_event(ScrollWheelEvent {
        position: pos(70., 100.),
        delta: ScrollDelta::Pixels(pos(0., 30.)),
        modifiers: Modifiers {
            platform: true,
            ..Default::default()
        },
        ..Default::default()
    });
    assert_eq!(handle(cx), c);
    cx.simulate_resize(size(px(420.), px(270.)));
    cx.run_until_parked();
    let rail = bounds(cx);
    let viewport = cx.update(|win, _| crate::viewport(win));
    assert!(viewport.contains(&rail.origin) && viewport.contains(&rail.bottom_right()));
    assert!(rail.contains(&cx.debug_bounds("text").unwrap().bottom_right()));
    click(cx, "text");
    cx.update(|_, cx| assert!(view.read(cx).tool == crate::Tool::Text));
}

#[gpui::test]
fn overview_workspace_lifecycle(cx: &mut TestAppContext) {
    use gpui::{ScrollDelta, ScrollWheelEvent};
    let (_dir, view, cx) = overview_window(cx);
    cx.update(|_, cx| {
        let t = view.read(cx);
        assert!(t.book.active.is_none());
        assert!(t.book.workspaces.is_empty());
    });
    click(cx, "overview-new");
    let first = cx.update(|_, cx| {
        let t = view.read(cx);
        assert_eq!(t.book.workspaces.len(), 1);
        assert!(t.book.workspaces[0].open);
        t.book.current().unwrap().id
    });
    click(cx, "rectangle");
    drag(cx, pos(120., 150.), pos(200., 220.));
    cx.simulate_event(ScrollWheelEvent {
        position: pos(200., 200.),
        delta: ScrollDelta::Pixels(pos(0., 20.)),
        modifiers: Modifiers {
            platform: true,
            ..Default::default()
        },
        ..Default::default()
    });
    let camera = cx.update(|_, cx| view.read(cx).camera());

    click(cx, "overview");
    cx.update(|_, cx| {
        let t = view.read(cx);
        assert!(t.book.active.is_none());
        assert!(t.book.workspaces[0].open);
        assert_eq!(t.book.workspaces[0].document.objects.len(), 1);
    });
    click(cx, "overview-open");
    click(cx, "saved-0");
    cx.update(|_, cx| {
        let t = view.read(cx);
        assert_eq!(t.book.active, Some(first));
        assert_eq!(t.doc().objects.len(), 1);
        assert_eq!(t.camera().origin, camera.origin);
        assert_eq!(t.camera().zoom, camera.zoom);
    });

    click(cx, "tab-close-0");
    cx.update(|_, cx| {
        let t = view.read(cx);
        assert!(t.book.active.is_none());
        assert!(!t.book.workspaces[0].open);
        assert_eq!(t.book.workspaces[0].document.objects.len(), 1);
        assert_eq!(t.book.workspaces[0].camera.origin, camera.origin);
    });
    click(cx, "overview-open");
    click(cx, "saved-0");
    cx.update(|_, cx| {
        let t = view.read(cx);
        assert_eq!(t.book.active, Some(first));
        assert_eq!(t.doc().objects.len(), 1);
    });

    click(cx, "plus");
    click(cx, "new-workspace");
    let second = cx.update(|_, cx| {
        let t = view.read(cx);
        assert_eq!(t.book.workspaces.len(), 2);
        let second = t.book.current().unwrap().id;
        assert_ne!(second, first);
        second
    });
    click(cx, "tab-close-1");
    cx.update(|_, cx| {
        let t = view.read(cx);
        assert_eq!(t.book.active, Some(first));
        let closed = t.book.workspaces.iter().find(|w| w.id == second).unwrap();
        assert!(!closed.open);
    });
    click(cx, "tab-close-0");
    cx.update(|_, cx| {
        let t = view.read(cx);
        assert!(t.book.active.is_none());
        assert_eq!(t.book.workspaces.len(), 2);
        assert!(t.book.workspaces.iter().all(|w| !w.open));
        let original = t.book.workspaces.iter().find(|w| w.id == first).unwrap();
        assert_eq!(original.document.objects.len(), 1);
        assert_eq!(original.camera.origin, camera.origin);
    });
}
