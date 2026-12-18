use super::*;
use gpui::{SharedString, Stateful, linear_color_stop, linear_gradient, rgba};
use std::rc::Rc;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum PlayerStyle {
    Center,
    Rail,
}

#[derive(Clone, Copy)]
pub struct Player {
    pub playing: bool,
    pub muted: bool,
    pub position: f32,
    pub duration: f32,
    pub style: PlayerStyle,
}
#[derive(Clone, Copy)]
pub enum PlayerEvent {
    Playback(Playback),
    Mute(bool),
}

impl Theme {
    pub fn play_button(self, id: impl Into<ElementId>, playing: bool) -> Stateful<Div> {
        self.media_button(id).child(self.solid_icon(
            glyph(if playing { "pause" } else { "play" }).unwrap_or_default(),
            24.,
        ))
    }
    pub fn mute_button(self, id: impl Into<ElementId>, muted: bool) -> Stateful<Div> {
        self.media_button(id)
            .child(self.icon(glyph(if muted { "mute" } else { "volume" }).unwrap_or_default()))
    }
    fn media_button(self, id: impl Into<ElementId>) -> Stateful<Div> {
        row()
            .id(id)
            .occlude()
            .size(px(self.compact_height()))
            .flex_none()
            .justify_center()
            .cursor_pointer()
            .hover(|s| s.opacity(0.8))
            .active(|s| s.opacity(0.6))
    }
    pub fn clock(self, seconds: f32) -> Div {
        self.text(TextStyle::Mono, clock(seconds))
            .whitespace_nowrap()
    }
    pub fn media_choice(
        self,
        id: impl Into<ElementId>,
        name: impl Into<SharedString>,
        selected: bool,
        select: impl Fn(&mut App) + 'static,
        action: impl IntoElement,
    ) -> Div {
        row()
            .w_full()
            .child(
                self.item(id, selected)
                    .flex_1()
                    .child(self.text(TextStyle::Control, name).truncate())
                    .on_click(move |_, _, cx| select(cx)),
            )
            .child(action)
    }
    pub fn media(
        self,
        status: Status,
        picture: impl FnOnce() -> gpui::AnyElement,
        overlay: impl IntoElement,
    ) -> Div {
        div()
            .relative()
            .size_full()
            .overflow_hidden()
            .bg(rgb(self.canvas))
            .child(self.viewer(status, picture))
            .when(status == Status::Ready, |el| {
                el.child(div().absolute().inset_0().child(overlay))
            })
    }
    pub fn expanded(
        self,
        id: impl Into<ElementId>,
        content: impl IntoElement,
        close: impl Fn(&mut App) + 'static,
    ) -> Div {
        div()
            .relative()
            .size_full()
            .occlude()
            .bg(rgb(self.canvas))
            .child(content)
            .child(
                div().absolute().top(px(6.)).right(px(6.)).child(
                    self.button(id)
                        .bg(rgb(self.surface))
                        .child(self.icon(glyph("close").unwrap_or_default()))
                        .on_click(move |_, _, cx| close(cx)),
                ),
            )
    }
}
impl Player {
    pub fn render(
        self,
        id: impl Into<ElementId>,
        t: Theme,
        content: impl IntoElement,
        send: impl Fn(PlayerEvent, &mut App) + 'static,
    ) -> Stateful<Div> {
        let send = Rc::new(send);
        let toggle = send.clone();
        let seek = send.clone();
        let mut picture = column()
            .id("picture")
            .relative()
            .w_full()
            .flex_1()
            .min_h_0()
            .overflow_hidden()
            .cursor_pointer()
            .child(content)
            .on_click(move |_, _, cx| toggle(PlayerEvent::Playback(Playback::Toggle), cx));
        let update = move |e, cx: &mut App| seek(PlayerEvent::Playback(e), cx);
        let mute = t
            .mute_button("mute", self.muted)
            .on_click(move |_, _, cx| send(PlayerEvent::Mute(!self.muted), cx));
        let controls = match self.style {
            PlayerStyle::Rail => {
                rail(t, self.playing, self.position, self.duration, update).child(mute)
            }
            PlayerStyle::Center => {
                if !self.playing {
                    picture = picture.child(
                        row()
                            .absolute()
                            .inset_0()
                            .justify_center()
                            .child(t.solid_icon(glyph("play").unwrap_or_default(), 36.)),
                    );
                }
                let shade = linear_gradient(
                    180.,
                    linear_color_stop(rgba(0), 0.),
                    linear_color_stop(rgba(0x000000b3), 1.),
                );
                column()
                    .absolute()
                    .bottom_0()
                    .w_full()
                    .h(px(80.))
                    .justify_end()
                    .bg(shade)
                    .when(self.playing, |el| {
                        el.opacity(0.).group_hover("video", |s| s.opacity(1.))
                    })
                    .child(
                        row()
                            .w_full()
                            .px(px(12.))
                            .gap(px(4.))
                            .child(t.clock(self.position))
                            .child(label("/").text_color(rgb(t.muted)))
                            .child(t.clock(self.duration).text_color(rgb(t.muted)))
                            .child(div().flex_1())
                            .child(mute),
                    )
                    .child(seek_line(
                        "seek",
                        self.position / self.duration.max(0.001),
                        true,
                        update,
                    ))
            }
        };
        column()
            .id(id)
            .group("video")
            .relative()
            .size_full()
            .child(picture)
            .child(controls)
    }
}
