use super::*;
use crate::sample::update;
use gpui::{App, Keystroke};

fn action(
    cx: &Cx,
    edit: fn(&mut Arrangement),
) -> impl Fn(&gpui::ClickEvent, &mut gpui::Window, &mut App) + use<> {
    let send = update(cx, move |s, ()| {
        if let Some(a) = s.tracks.as_mut() {
            edit(a)
        }
    });
    move |_, _, cx| send((), cx)
}

impl Arrangement {
    fn target(&self) -> Option<Fade> {
        let (row, range) = self.tracks.options().overlay.range.as_ref()?;
        self.project.fade_target(*row, range.clone(), self.curve)
    }
    fn fade(&mut self) {
        if let Some(target) = self.target()
            && let Some(next) = self.project.apply_fade(target)
        {
            self.commit(Rc::new(next));
        }
    }
    fn removal(&self, target: Fade) -> Option<Fade> {
        match target {
            Fade::Crossfade(link) => self
                .project
                .transitions()
                .any(|(l, _)| l.left == link.left && l.right == link.right)
                .then_some(target),
            Fade::Edge(mut change) => {
                let (left, right) = self.project.get(change.id)?.clip.fades();
                change.delta = match change.operation {
                    Operation::Edit(Edit::FadeIn) if left > 0 => -i64::from(left),
                    Operation::Edit(Edit::FadeOut) if right > 0 => i64::from(right),
                    _ => return None,
                };
                Some(Fade::Edge(change))
            }
        }
    }
    fn remove(&mut self) {
        let Some(target) = self.target().and_then(|t| self.removal(t)) else {
            return;
        };
        let mut next = self.project.as_ref().clone();
        match target {
            Fade::Crossfade(link) => next.unlink(link.left, link.right),
            Fade::Edge(_) => {
                let Some(cleared) = self.project.apply_fade(target) else {
                    return;
                };
                next = cleared;
            }
        }
        self.commit(Rc::new(next));
    }
    pub fn key(&mut self, key: &Keystroke) -> bool {
        let m = key.modifiers;
        if m.platform || m.control {
            if key.key != "z" {
                return false;
            }
            self.undo(m.shift);
            return true;
        }
        match key.key.as_str() {
            "f" if self.target().is_some() => self.fade(),
            "escape" => {
                self.tracks.options_mut().tool = TrackTool::Select;
                self.tracks.options_mut().overlay.range = None;
            }
            "backspace" | "delete" if self.target().is_some() => self.remove(),
            _ => return false,
        }
        true
    }
    pub fn zoom_controls(&self, t: Theme, cx: &Cx) -> Div {
        let t = t.scaled(0.85);
        row()
            .absolute()
            .top_0()
            .left_0()
            .h(px(32.))
            .w(px(112.))
            .bg(rgb(t.field))
            .child(
                t.button("fit")
                    .flex_1()
                    .child(label("Fit"))
                    .on_click(action(cx, |a| a.tracks.set_window(0..END))),
            )
            .child(
                t.button("magnet")
                    .flex_1()
                    .child(label("Snap"))
                    .when(self.tracks.options().snap > 0, |el| el.bg(rgb(t.hover)))
                    .on_click(action(cx, |a| {
                        a.tracks.options_mut().snap = u32::from(a.tracks.options().snap == 0)
                    })),
            )
    }
    fn info(&self) -> String {
        if let Some(d) = self.delta {
            return format!("{d:+} frames");
        }
        if let Some((_, range)) = &self.tracks.options().overlay.range {
            return format!("{} – {}", range.start, range.end);
        }
        if self.tracks.options().tool != TrackTool::Select {
            return match self.tracks.options().tool {
                TrackTool::Range => "Select one edge or cut",
                TrackTool::Roll => "Drag a shared edge",
                TrackTool::Ripple => "Trim to shift later clips",
                _ => "Drag a middle clip",
            }
            .into();
        }
        let group = self.tracks.selection();
        if group.len() > 1 {
            return format!("{} clips", group.len());
        }
        group
            .first()
            .and_then(|id| self.project.get(*id))
            .map_or_else(
                || "Select a clip".into(),
                |t| {
                    format!(
                        "{} – {}   ·   Source {}",
                        t.clip.start(),
                        t.clip.end(),
                        t.clip.source().map_or(0, |s| s.offset)
                    )
                },
            )
    }
    pub fn edit_controls(&self, t: Theme, cx: &Cx) -> Div {
        use TrackTool::*;
        let t = t.scaled(0.85);
        let tool = t.select(
            "edit-tool",
            [
                (Select, "Select"),
                (Range, "Range"),
                (Roll, "Roll"),
                (Ripple, "Ripple"),
                (Slide, "Slide"),
            ],
            self.tracks.options().tool,
            update(cx, |s, tool| {
                if let Some(a) = s.tracks.as_mut() {
                    a.tracks.options_mut().tool = tool;
                    a.tracks.options_mut().overlay = Default::default();
                }
            }),
        );
        row()
            .w_full()
            .flex_none()
            .gap(px(4.))
            .child(tool)
            .child(
                label(self.info())
                    .pl(px(6.))
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .text_color(rgb(t.muted)),
            )
            .child(
                t.button("undo")
                    .child(label("Undo"))
                    .on_click(action(cx, |a| a.undo(false))),
            )
            .child(
                t.button("redo")
                    .child(label("Redo"))
                    .on_click(action(cx, |a| a.undo(true))),
            )
    }

    pub fn range_controls(&self, t: Theme, cx: &Cx) -> Div {
        let t = t.scaled(0.86);
        let mut bar = row().flex_none().w_full().h(px(t.height)).gap(px(4.));
        let Some(target) = self.target() else {
            return bar.child(
                label("Drag across one edge or a shared cut")
                    .pl(px(6.))
                    .text_color(rgb(t.muted))
                    .truncate(),
            );
        };
        let title =
            match target {
                Fade::Edge(_) => "Fade".to_string(),
                Fade::Crossfade(link) => {
                    let curve = match self.curve {
                        Falloff::Linear => "Linear",
                        Falloff::Smooth => "Smooth",
                        Falloff::EqualPower => "Equal power",
                    };
                    bar = bar.child(t.button("curve").flex_1().child(label(curve)).on_click(
                        action(cx, |a| {
                            a.curve = match a.curve {
                                Falloff::Smooth => Falloff::EqualPower,
                                Falloff::EqualPower => Falloff::Linear,
                                Falloff::Linear => Falloff::Smooth,
                            };
                        }),
                    ));
                    format!("Crossfade {}f", link.before + link.after)
                }
            };
        bar.child(
            t.button("fade")
                .flex_1()
                .bg(rgb(t.hover))
                .child(label(title))
                .on_click(action(cx, Self::fade)),
        )
        .when(self.removal(target).is_some(), |bar| {
            bar.child(
                t.button("remove")
                    .flex_1()
                    .child(label("Remove"))
                    .on_click(action(cx, Self::remove)),
            )
        })
    }
}
