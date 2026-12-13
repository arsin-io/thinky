use super::*;
use gpui_component::input::Input;

#[derive(Copy, Clone, PartialEq)]
pub enum Field {
    Name,
    Text,
}
pub struct Editor {
    pub field: Field,
    pub id: Uuid,
    pub input: Entity<InputState>,
}

impl Thinky {
    pub fn finish_edit(&mut self, cx: &App) {
        if let Some(editor) = self.editor.take() {
            if editor.field == Field::Name {
                let name = editor.input.read(cx).value();
                if !name.trim().is_empty()
                    && let Some(w) = self.book.workspaces.iter_mut().find(|w| w.id == editor.id)
                {
                    w.name = name.trim().to_owned();
                }
            }
            self.save();
        }
    }
    pub fn start_rename(&mut self, id: Uuid, window: &mut Window, cx: &mut Context<Self>) {
        self.switch(id, window, cx);
        self.open_editor(
            Field::Name,
            id,
            self.book.current().expect("an open workspace").name.clone(),
            window,
            cx,
        );
    }
    pub fn edit_text(&mut self, id: Uuid, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(Object {
            content: Content::Text { text },
            ..
        }) = self.doc().object(id)
        {
            let value = text.clone();
            self.selected = Some(id);
            self.open_editor(Field::Text, id, value, window, cx);
        }
    }
    fn open_editor(
        &mut self,
        field: Field,
        id: Uuid,
        value: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        window.prevent_default();
        self.space = false;
        let input = cx.new(|cx| {
            let mut state = InputState::new(window, cx);
            if field == Field::Text {
                state = state.multi_line(true).soft_wrap(false).searchable(false);
            }
            state.default_value(value)
        });
        cx.subscribe_in(&input, window, move |this, src, event, win, cx| {
            if !this.editor.as_ref().is_some_and(|e| e.input == *src) {
                return;
            }
            match event {
                InputEvent::Change if field == Field::Text => {
                    let text = src.read(cx).value().to_string();
                    if let Some(o) = this.doc_mut().objects.iter_mut().find(|o| o.id == id) {
                        o.bounds.size = text_size(&text, win);
                        o.content = Content::Text { text };
                        this.save_soon(cx);
                    }
                }
                InputEvent::Blur => this.finish_edit(cx),
                InputEvent::PressEnter { .. } if field == Field::Name => {
                    this.finish_edit(cx);
                    this.focus.focus(win);
                }
                _ => {}
            }
            cx.notify();
        })
        .detach();
        input.focus_handle(cx).focus(window);
        self.editor = Some(Editor { field, id, input });
        cx.notify();
    }
    pub fn inline_input(&self) -> Option<Div> {
        let e = self.editor.as_ref()?;
        if e.field != Field::Text {
            return None;
        }
        let r = self
            .camera()
            .project(self.doc().object(e.id)?.bounds, Pos::default());
        let zoom = self.camera().zoom;
        Some(
            placed(r).occlude().child(
                Input::new(&e.input)
                    .appearance(false)
                    .h_full()
                    .p_0()
                    .text_size(px(16. * zoom))
                    .line_height(px(22. * zoom)),
            ),
        )
    }
}
fn text_size(text: &str, win: &Window) -> Size<Pixels> {
    let mut width = px(64.);
    let mut height = px(0.);
    for line in text.split('\n') {
        let run = TextRun {
            len: line.len(),
            font: font(".SystemUIFont"),
            color: theme(win.appearance()).text,
            background_color: None,
            underline: None,
            strikethrough: None,
        };
        let layout = win
            .text_system()
            .shape_line(line.to_owned().into(), px(16.), &[run], None);
        width = width.max(layout.width + px(12.));
        height += px(22.);
    }
    size(width, height)
}
