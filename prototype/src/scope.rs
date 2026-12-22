//! Local interaction and update policies. Keep a scope in its owning entity.
//! No global listeners, shared undo stack or always-running timer.

mod frames;

use crate::{gesture::Phase, history::History};
use gpui::{App, Div, KeyDownEvent, Keystroke, prelude::*};

pub use frames::FrameScope;

/// One continuous edit at a time. A field cannot commit another field's preview.
pub struct EditScope<K, T> {
    active: Option<K>,
    history: History<T>,
}
impl<K: Eq, T: Clone + PartialEq> EditScope<K, T> {
    pub fn new(value: T, limit: usize) -> Self {
        Self {
            active: None,
            history: History::new(value, limit),
        }
    }
    pub fn value(&self) -> &T {
        self.history.value()
    }
    pub fn active(&self) -> Option<&K> {
        self.active.as_ref()
    }
    pub fn edit(&mut self, key: K, phase: Phase, apply: impl FnOnce(&mut T)) {
        match (&self.active, phase) {
            (Some(k), _) if *k != key => return,
            (None, Phase::Preview | Phase::Cancel) => return,
            (None, Phase::Begin) => self.active = Some(key),
            (_, Phase::Cancel | Phase::Commit) => self.active = None,
            _ => {}
        }
        self.history.edit(phase, apply);
    }
    pub fn cancel(&mut self) {
        if self.active.take().is_some() {
            self.history.edit(Phase::Cancel, |_| {});
        }
    }
    pub fn undo(&mut self) -> Option<&T> {
        self.history.undo()
    }
    pub fn redo(&mut self) -> Option<&T> {
        self.history.redo()
    }
}

/// A local key map. Bind a replacement chord or remove an action without
/// changing how the action is handled. Unmatched keys continue to ancestors.
pub struct InputScope<A>(Vec<(Keystroke, A)>);
impl<A: PartialEq + Clone + 'static> InputScope<A> {
    pub fn new(bindings: impl IntoIterator<Item = (Keystroke, A)>) -> Self {
        let mut scope = Self(Vec::new());
        for (key, action) in bindings {
            scope.bind(key, action);
        }
        scope
    }
    pub fn bind(&mut self, key: Keystroke, action: A) {
        self.0
            .retain(|(k, _)| k.key != key.key || k.modifiers != key.modifiers);
        self.0.push((key, action));
    }
    pub fn unbind(&mut self, action: &A) {
        self.0.retain(|(_, a)| a != action);
    }
    pub fn action(&self, key: &Keystroke) -> Option<&A> {
        self.0
            .iter()
            .find(|(k, _)| k.key == key.key && k.modifiers == key.modifiers)
            .map(|(_, a)| a)
    }
    /// Wrap focusable content. Child editors get first refusal.
    pub fn wrap(self, body: impl IntoElement, run: impl Fn(A, &mut App) + 'static) -> Div {
        gpui::div()
            .w_full()
            .child(body)
            .on_key_down(move |e: &KeyDownEvent, _, cx| {
                if let Some(a) = self.action(&e.keystroke) {
                    run(a.clone(), cx);
                    cx.stop_propagation();
                }
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn one_target_per_gesture() {
        let mut s = EditScope::new((20, 70), 5);
        s.edit("a", Phase::Begin, |_| {});
        s.edit("a", Phase::Preview, |v| v.0 += 5);
        s.edit("b", Phase::Commit, |v| v.1 += 1);
        assert_eq!(s.value(), &(25, 70));
        assert!(s.undo().is_none());
        s.cancel();
        assert_eq!(s.value(), &(20, 70));
        s.edit("b", Phase::Commit, |v| v.1 += 2);
        assert_eq!(s.undo(), Some(&(20, 70)));
        assert_eq!(s.redo(), Some(&(20, 72)));
    }
    #[test]
    fn local_shortcut_replacement() {
        let a = Keystroke::parse("alt-g").unwrap();
        let mut keys = InputScope::new([(a.clone(), 1)]);
        keys.bind(a.clone(), 2);
        assert_eq!(keys.action(&a), Some(&2));
        assert_eq!(keys.action(&Keystroke::parse("g").unwrap()), None);
        keys.unbind(&2);
        assert_eq!(keys.action(&a), None);
    }
}
