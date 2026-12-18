use gpui::{App, Entity};
use lightforest_ui::{gesture::Phase, history::History};

use super::patch::Patch;

pub struct Editor(History<Patch>);
impl Default for Editor {
    fn default() -> Self {
        Self(History::new(Patch::default(), 256))
    }
}

impl Editor {
    pub fn value(&self) -> Patch {
        *self.0.value()
    }
    pub fn change(
        model: &Entity<Self>,
        cx: &mut App,
        phase: Phase,
        change: impl FnOnce(&mut Patch),
    ) {
        model.update(cx, |editor, cx| {
            let previous = editor.value();
            editor.0.edit(phase, change);
            if editor.value() != previous {
                cx.notify()
            }
        })
    }
    pub fn step(model: &Entity<Self>, redo: bool, cx: &mut App) {
        model.update(cx, |editor, cx| {
            let changed = if redo {
                editor.0.redo()
            } else {
                editor.0.undo()
            };
            if changed.is_some() {
                cx.notify()
            }
        })
    }
}
