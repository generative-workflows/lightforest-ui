use super::LabelMode;
use crate::desktop::{Desktop, Id, NAMES};
use crate::shortcuts::EditorMode;
use gpui::{ClipboardItem, EventEmitter};
use lightforest_ui::{forms::InputState, prelude::*};

pub struct Request {
    pub id: Id,
    pub mode: EditorMode,
}

impl EventEmitter<Request> for Desktop {}

pub struct Editor {
    pub id: Id,
    pub mode: EditorMode,
    pub input: Entity<InputState>,
}

#[cfg(all(not(test), feature = "capture"))]
impl Editor {
    pub fn example(&self, w: &mut Window, cx: &mut App) {
        self.input.update(cx, |field, cx| {
            field.set_value("Mark the loudest peak on each channel", w, cx)
        });
    }
}

pub fn listen(w: &Window, cx: &mut Context<Desktop>) {
    cx.subscribe_in(&cx.entity(), w, |s, _, request: &Request, w, cx| {
        let id = request.id;
        if !s.views.contains_key(&id) {
            return;
        }
        let rename = request.mode == EditorMode::Rename;
        let hint = if rename {
            "Region name"
        } else {
            "What would you like to change?"
        };
        let input = cx.new(|cx| InputState::new(w, cx).placeholder(hint));
        if rename {
            let name = s.region_name(id).to_owned();
            input.update(cx, |i, cx| i.set_value(name, w, cx));
        }
        s.transition = None;
        s.editor = Some(Editor {
            id,
            mode: request.mode,
            input,
        });
        s.focus_editor(w, cx);
        cx.notify();
    })
    .detach();
}

impl Desktop {
    pub fn region_name(&self, id: Id) -> &str {
        self.names
            .get(&id)
            .map(String::as_str)
            .unwrap_or(NAMES[self.views[&id].0])
    }

    pub fn focus_editor(&self, w: &mut Window, cx: &mut Context<Self>) {
        self.focus.focus(w, cx);
        cx.defer_in(w, |s, w, cx| {
            if let Some(editor) = &s.editor
                && editor.mode != EditorMode::PickRegion
            {
                editor.input.update(cx, |field, cx| {
                    field.focus(w, cx);
                    if editor.mode == EditorMode::Rename {
                        field.select_all(w, cx);
                    }
                });
            }
        });
    }

    pub fn targeted(&self, id: Id) -> bool {
        self.editor.as_ref().is_some_and(|e| e.id == id)
    }

    pub fn editor_key(&mut self, key: &str, w: &mut Window, cx: &mut Context<Self>) {
        match key {
            "escape" => self.dismiss_editor(w, cx),
            "enter" => self.submit_editor(w, cx),
            _ => return,
        }
        cx.stop_propagation();
    }

    pub fn dismiss_editor(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        if let Some(editor) = &mut self.editor
            && editor.mode == EditorMode::PickRegion
            && !editor.input.read(cx).value().is_empty()
        {
            editor.mode = EditorMode::Prompt;
            self.focus_editor(w, cx);
        } else {
            self.editor = None;
            self.focus.focus(w, cx);
        }
        cx.notify();
    }

    pub fn submit_editor(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        let Some(editor) = &self.editor else { return };
        let id = editor.id;
        let value = editor.input.read(cx).value().trim().to_owned();
        match editor.mode {
            EditorMode::Rename => {
                let before = self.snapshot();
                if value.is_empty() || value == NAMES[self.views[&id].0] {
                    self.names.remove(&id);
                } else {
                    self.names.insert(id, value);
                }
                self.record(before);
                if self.labels == LabelMode::Hidden && self.names.contains_key(&id) {
                    self.labels = LabelMode::Focused;
                }
            }
            EditorMode::Prompt if !value.is_empty() => {
                let workspace = if self.scratch {
                    "Scratchpad".to_owned()
                } else {
                    format!("Workspace {}", self.active + 1)
                };
                let kind = NAMES[self.views[&id].0];
                let title = self
                    .names
                    .get(&id)
                    .map_or_else(|| kind.to_owned(), |n| format!("{n} ({kind})"));
                let text = format!("Lightforest · {workspace} · Region {id} · {title}\n\n{value}");
                cx.write_to_clipboard(ClipboardItem::new_string(text));
            }
            EditorMode::PickRegion | EditorMode::Prompt => return,
        }
        self.dismiss_editor(w, cx);
    }
}
