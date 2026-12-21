use gpui::{
    AnyElement, Div, ParentElement, PathBuilder, Rgba, SharedString, Styled, canvas, div, point, px,
};

use super::label;
use crate::layout::{column, row};
use crate::theme::Theme;

const CAPTION_HEIGHT: f32 = 18.;

/// Paint the preview over the tinted surface, under the selection and fades.
pub fn clip_face(
    theme: &Theme,
    title: impl Into<SharedString>,
    color: Rgba,
    selected: bool,
    fades: [f32; 2],
    preview: Option<AnyElement>,
) -> Div {
    let mut face = column()
        .relative()
        .size_full()
        .border_r_1()
        .border_color(theme.canvas)
        .bg(theme.surface)
        .child(
            row()
                .flex_none()
                .w_full()
                .h(px(CAPTION_HEIGHT))
                .px(theme.gap * 2.)
                .bg(color)
                .child(label(theme, title).text_color(theme.canvas).truncate()),
        )
        .child(
            div()
                .relative()
                .flex_1()
                .min_h_0()
                .w_full()
                .overflow_hidden()
                .bg(Rgba {
                    a: if selected { 115. / 255. } else { 82. / 255. },
                    ..color
                })
                .children(preview.map(|child| column().size_full().opacity(0.7).child(child))),
        );
    if selected {
        face = face.child(
            div()
                .absolute()
                .inset_0()
                .border_2()
                .border_color(theme.foreground),
        );
    }
    let clip = div()
        .relative()
        .size_full()
        .min_w_0()
        .overflow_hidden()
        .child(face);
    if fades == [0., 0.] {
        return clip;
    }
    let shade = Rgba {
        a: 0.6,
        ..theme.canvas
    };
    clip.child(
        canvas(
            |_, _, _| (),
            move |b, _, window, _| {
                let width = b.size.width;
                let height = b.size.height - px(CAPTION_HEIGHT);
                if height <= px(0.) {
                    return;
                }
                let origin = b.origin + point(px(0.), px(CAPTION_HEIGHT));
                for (edge, length) in [(px(0.), fades[0]), (width, -fades[1])] {
                    if length == 0. {
                        continue;
                    }
                    let corner = origin + point(edge, px(0.));
                    let mut path = PathBuilder::fill();
                    path.move_to(corner);
                    path.line_to(corner + point(px(0.), height));
                    path.line_to(origin + point(edge + width * length, px(0.)));
                    path.close();
                    if let Ok(path) = path.build() {
                        window.paint_path(path, shade);
                    }
                }
            },
        )
        .absolute()
        .inset_0(),
    )
}
