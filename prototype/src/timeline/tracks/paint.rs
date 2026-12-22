use super::*;
use gpui::rgba;

pub fn render_take(
    take: Take,
    (color, body): (u32, impl IntoElement),
    end: u32,
    tool: TrackTool,
) -> Div {
    let f = end as f32;
    let c = take.clip;
    let mut face = clip(c.start() as f32 / f, c.duration() as f32 / f, color)
        .child(body)
        .when(c.fades() != (0, 0), |el| el.child(block::envelope(c)));
    if tool == TrackTool::Range {
        return face.cursor(CursorStyle::Crosshair);
    }
    if take.locked {
        return face.opacity(0.55).cursor(CursorStyle::OperationNotAllowed);
    }
    face = face.cursor(if tool == TrackTool::Slide {
        CursorStyle::ResizeLeftRight
    } else {
        CursorStyle::OpenHand
    });
    for left in [true, false] {
        face = face.child(
            div()
                .absolute()
                .top_0()
                .bottom_0()
                .w(px(crate::timeline::TRIM_HANDLE))
                .max_w(relative(crate::timeline::MAX_TRIM_FRACTION))
                .when(left, |d| d.left_0())
                .when(!left, |d| d.right_0())
                .cursor(CursorStyle::ResizeLeftRight),
        );
    }
    face
}

impl TrackOverlay {
    pub fn draw(&self, index: usize, view: TimeWindow) -> Vec<Div> {
        let mut children = Vec::new();
        if let Some((_, range)) = self.range.as_ref().filter(|(i, _)| *i == index) {
            children.push(
                div()
                    .absolute()
                    .top_0()
                    .bottom_0()
                    .left(relative(view.fraction(range.start)))
                    .w(relative(range.len() as f32 / view.span() as f32))
                    .bg(rgba(INK << 8 | 0x38))
                    .border_x_1()
                    .border_color(rgb(INK)),
            );
        }
        if let Some((_, clip)) = self.ghost.filter(|(i, _)| *i == index) {
            children.push(
                div()
                    .absolute()
                    .top(px(2.))
                    .bottom(px(2.))
                    .left(relative(view.fraction(clip.start())))
                    .w(relative(clip.duration() as f32 / view.span() as f32))
                    .bg(rgba(SURFACE << 8 | 0x88))
                    .border_1()
                    .border_color(rgba(INK << 8 | 0xaa))
                    .cursor(CursorStyle::OperationNotAllowed),
            );
        }
        if let Some(tick) = self.guide {
            children.push(
                div()
                    .absolute()
                    .top_0()
                    .bottom_0()
                    .left(relative(view.fraction(tick)))
                    .w(px(1.))
                    .bg(rgb(INK)),
            );
        }
        children
    }
}
