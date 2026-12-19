use gpui::{
    Context, Div, FontWeight, IntoElement, ParentElement, Render, Styled, TestAppContext,
    VisualTestContext, WhiteSpace, Window, div, px,
};
use lightforest_ui::components::{
    MediaStatus, caption, elapsed_time, labeled_dial, level_meter, media_placeholder,
    navigation_message, navigation_status, sigil, sparkbars, sparkline, title,
};
use lightforest_ui::theme::Theme;

struct Example(fn(&Theme) -> Div);

impl Render for Example {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().child((self.0)(&Theme::default()))
    }
}

fn draw(cx: &mut TestAppContext, example: fn(&Theme) -> Div) -> &mut VisualTestContext {
    let (_, window) = cx.add_window_view(|_, _| Example(example));
    window.update(|w, cx| w.draw(cx).clear(cx));
    window
}

#[gpui::test]
fn sparkline_marks_isolated_samples_and_leaves_gaps(cx: &mut TestAppContext) {
    let window = draw(cx, |theme| {
        sparkline(theme, [1.5, f32::NAN, 0.5, f32::NAN, -0.2])
            .w(px(100.))
            .h(px(20.))
    });
    assert_eq!(
        painted_rects(window, Theme::default().accent),
        [(0., 0., 2., 2.), (49., 9., 2., 2.), (98., 18., 2., 2.),]
    );
}

#[gpui::test]
fn sparkbars_keep_the_peak_in_each_pixel_column(cx: &mut TestAppContext) {
    let window = draw(cx, |theme| {
        sparkbars(theme, [0.25, 0.5, -1., 0., 1.5, 0.25])
            .w(px(3.))
            .h(px(20.))
    });
    let bars = painted_rects(window, Theme::default().accent);
    assert_eq!(bars, [(0., 10., 1., 10.), (2., 0., 1., 20.)]);
}

fn painted_rects(window: &mut VisualTestContext, color: gpui::Rgba) -> Vec<(f32, f32, f32, f32)> {
    window.update(|w, _| {
        let scale = w.scale_factor();
        w.painted_quads()
            .into_iter()
            .filter(|q| q.background == color.into())
            .map(|q| {
                (
                    q.bounds.left().as_f32() / scale,
                    q.bounds.top().as_f32() / scale,
                    q.bounds.size.width.as_f32() / scale,
                    q.bounds.size.height.as_f32() / scale,
                )
            })
            .collect()
    })
}

#[gpui::test]
fn meter_leaves_room_for_the_readout_and_paints_ticks_and_peak(cx: &mut TestAppContext) {
    let window = draw(cx, |theme| {
        level_meter(theme, 0.5, Some(0.8), "").w(px(48.))
    });
    let theme = Theme::default();
    assert_eq!(painted_rects(window, theme.control), [(0., 4., 40., 8.)]);
    assert_eq!(painted_rects(window, theme.accent), [(0., 4., 20., 8.)]);
    assert_eq!(painted_rects(window, theme.foreground), [(31., 4., 1., 8.)]);
    let ticks = painted_rects(window, theme.canvas);
    assert_eq!(ticks.len(), 8);
    assert_eq!(ticks[0], (4., 4., 1., 8.));
    assert_eq!(ticks[7], (39., 4., 1., 8.));
}

#[test]
fn sigil_reserves_its_visible_size_even_when_controls_are_scaled() {
    let theme = Theme {
        control_height: px(48.),
        ..Theme::default()
    };
    let mut mark = sigil(&theme, px(20.));
    assert_eq!(mark.style().size.width, Some(px(20.).into()));
    assert_eq!(mark.style().size.height, Some(px(20.).into()));
    assert_eq!(mark.style().flex_shrink, Some(0.));
}

#[test]
fn navigation_message_and_status_frame_opposite_edges_of_the_list() {
    let theme = Theme::default();
    let mut message = navigation_message(&theme, "No matches");
    let mut status = navigation_status(&theme, "0 of 60");
    let row = message.style();
    assert_eq!(row.size.height, Some(px(32.).into()));
    assert_eq!(row.padding.left, Some(px(16.).into()));
    assert_eq!(row.border_widths.bottom, Some(px(1.).into()));
    assert_eq!(row.background, Some(theme.canvas.into()));
    let footer = status.style();
    assert_eq!(footer.size.height, Some(px(40.).into()));
    assert_eq!(footer.padding.left, Some(px(16.).into()));
    assert_eq!(footer.border_widths.top, Some(px(1.).into()));
    assert_eq!(footer.text.color, Some(theme.muted.into()));
}

#[test]
fn media_placeholders_center_the_message_over_the_canvas() {
    let theme = Theme {
        gap: px(6.),
        ..Theme::default()
    };
    for status in [MediaStatus::Empty, MediaStatus::Loading, MediaStatus::Error] {
        let mut placeholder = media_placeholder(&theme, status, "No frame");
        let style = placeholder.style();
        assert_eq!(style.background, Some(theme.canvas.into()));
        assert_eq!(style.gap.height, Some(px(12.).into()));
        assert_eq!(style.align_items, Some(gpui::AlignItems::Center));
        assert_eq!(style.justify_content, Some(gpui::JustifyContent::Center));
    }
}

#[test]
fn labeled_dial_fits_two_lines_of_text_in_one_compact_row() {
    let theme = Theme {
        control_height: px(40.),
        gap: px(6.),
        ..Theme::default()
    };
    let mut dial = labeled_dial(&theme, "Gain", 0.5, "-12 dB");
    assert_eq!(dial.style().size.height, Some(px(35.).into()));
    assert_eq!(dial.style().gap.width, Some(px(9.).into()));
}

#[test]
fn elapsed_time_uses_a_full_size_monospaced_readout() {
    let theme = Theme::default();
    let mut time = elapsed_time(&theme, 65.8);
    let style = &time.style().text;
    let family = if cfg!(target_os = "macos") {
        "Menlo"
    } else if cfg!(target_os = "windows") {
        "Consolas"
    } else {
        "DejaVu Sans Mono"
    };
    assert_eq!(style.font_family.as_deref(), Some(family));
    assert_eq!(style.font_size, Some(px(12.).into()));
    assert_eq!(style.white_space, Some(WhiteSpace::Nowrap));
    assert_eq!(style.color, Some(theme.foreground.into()));
}

#[test]
fn title_and_caption_keep_their_type_sizes_and_truncate_at_both_scales() {
    for (height, heading, line, detail, baseline) in
        [(32., 14., 20., 11., 16.), (48., 21., 30., 16.5, 24.)]
    {
        let theme = Theme {
            control_height: px(height),
            ..Theme::default()
        };
        let mut title = title(&theme, "Session overview");
        let mut caption = caption(&theme, "24 FPS");
        let main = &title.style().text;
        let sub = &caption.style().text;
        assert_eq!(main.font_family.as_deref(), Some("Inter"));
        assert_eq!(main.font_weight, Some(FontWeight::MEDIUM));
        assert_eq!(main.color, Some(theme.foreground.into()));
        assert_eq!(main.font_size, Some(px(heading).into()));
        assert_eq!(main.line_height, Some(px(line).into()));
        assert_eq!(sub.font_weight, Some(FontWeight::NORMAL));
        assert_eq!(sub.color, Some(theme.muted.into()));
        assert_eq!(sub.font_size, Some(px(detail).into()));
        assert_eq!(sub.line_height, Some(px(baseline).into()));
        for style in [main, sub] {
            assert_eq!(style.white_space, Some(WhiteSpace::Nowrap));
            assert!(style.text_overflow.is_some());
        }
    }
}
