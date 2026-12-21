use gpui::{
    Axis, Context, Div, FontWeight, IntoElement, ParentElement, Render, Styled, TestAppContext,
    VisualTestContext, WhiteSpace, Window, div, point, px, rgb,
};
use lightforest_ui::components::{
    MediaStatus, PlotSamples, axis_label, caption, choice_tab, clip_face, control_tab,
    elapsed_time, key_curve, labeled_dial, level_meter, media_placeholder, navigation_heading,
    navigation_message, navigation_status, peak_envelope, playhead, range_track, scope,
    scroll_thumb, seek_track, sigil, sparkbars, sparkline, spectrum, time_readout, time_scale,
    title, track_grid, track_heading, waveform,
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
fn timeline_visuals_draw_grid_playhead_and_brackets_at_supplied_positions(cx: &mut TestAppContext) {
    let theme = Theme::default();
    let grid = draw(cx, |theme| track_grid(theme, 2).w(px(200.)).h(px(40.)));
    let lines: Vec<_> = painted_rects(grid, theme.border)
        .into_iter()
        .filter(|r| r.2 == 1.)
        .collect();
    assert_eq!(lines, [(0., 1., 1., 39.), (100., 1., 1., 39.)]);
    let line = draw(cx, |theme| {
        playhead(theme, 0.25, true).w(px(200.)).h(px(80.))
    });
    let cap = painted_rects(line, theme.foreground);
    assert!(cap.contains(&(50., 0., 1., 80.)));
    assert!(cap.contains(&(45., 0., 11., 1.)));
    assert!(cap.contains(&(50., 10., 1., 1.)));
    let range = draw(cx, |theme| range_track(theme, 0.25, 0.75).w(px(200.)));
    assert_eq!(painted_rects(range, rgb(0x282828)), [(50., 0., 100., 12.)]);
}

#[gpui::test]
fn crowded_ruler_and_lane_round_their_quarter_ticks_together(cx: &mut TestAppContext) {
    let ruler = draw(cx, |theme| {
        time_scale(theme, (0..14).map(|n| format!("{n:02}:00"))).w(px(237.))
    });
    let ticks = painted_rects(ruler, Theme::default().border);
    let lane = draw(cx, |theme| track_grid(theme, 14).w(px(237.)).h(px(48.)));
    let lines = painted_rects(lane, rgb(0x282828));
    assert_eq!(ticks.len(), 42);
    assert!(
        ticks
            .iter()
            .map(|tick| tick.0)
            .eq(lines.iter().map(|line| line.0))
    );
}

#[gpui::test]
fn track_colors_and_selection_are_independent_of_the_preview(cx: &mut TestAppContext) {
    let window = draw(cx, |theme| {
        let preview = peak_envelope(PlotSamples::full([0.5, 1.]), theme.accent);
        div()
            .w(px(240.))
            .child(time_scale(theme, ["0".into(), "10".into()]))
            .child(track_heading(theme, "Voice", theme.success, true).h(px(32.)))
            .child(
                clip_face(
                    theme,
                    "Spoken",
                    theme.accent,
                    true,
                    [0.2, 0.1],
                    Some(preview.into_any_element()),
                )
                .h(px(64.)),
            )
            .child(key_curve(theme, [point(0., 1.), point(1., 0.)], theme.success).h(px(32.)))
            .child(time_readout(theme, "00:10:00:12"))
    });
    let theme = Theme::default();
    let accents = painted_rects(window, theme.accent);
    assert!(accents.contains(&(4., 42., 2., 12.)));
    assert!(accents.contains(&(0., 64., 239., 18.)));
    assert_eq!(
        painted_rects(window, theme.selected),
        [(0., 32., 240., 32.)]
    );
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

#[gpui::test]
fn spectrum_keeps_each_channels_peaks_in_paint_order(cx: &mut TestAppContext) {
    let window = draw(cx, |theme| {
        spectrum(
            theme,
            [
                (PlotSamples::full([0., 0.5, 0., 1.]), theme.accent),
                (PlotSamples::full([1., 0., 0.25, 0.]), theme.warning),
            ],
        )
        .w(px(2.))
        .h(px(20.))
    });
    let theme = Theme::default();
    assert_eq!(
        painted_rects(window, theme.accent),
        [(0., 10., 1., 10.), (1., 0., 1., 20.)]
    );
    assert_eq!(
        painted_rects(window, theme.warning),
        [(0., 0., 1., 20.), (1., 15., 1., 5.)]
    );
}

#[gpui::test]
fn scope_centers_its_reference_line_and_handles_gaps(cx: &mut TestAppContext) {
    let window = draw(cx, |theme| {
        scope(theme, PlotSamples::full([f32::NAN, -1., 0., 1., f32::NAN]))
            .w(px(80.))
            .h(px(40.))
    });
    let theme = Theme::default();
    assert_eq!(
        painted_rects(window, gpui::rgb(0x323232)),
        [(0., 20., 80., 1.)]
    );
    assert_eq!(painted_rects(window, theme.surface).len(), 9);
}

#[gpui::test]
fn playhead_draws_inside_the_trailing_edge_of_both_tracks(cx: &mut TestAppContext) {
    let line = draw(cx, |theme| seek_track(theme, 1.).w(px(100.)));
    assert_eq!(
        painted_rects(line, Theme::default().foreground),
        [(0., 13., 100., 2.), (98., 8., 2., 12.),]
    );
    assert_eq!(
        painted_rects(line, gpui::rgba(0xfafafa38)),
        [(0., 13., 100., 2.)]
    );
    let wave = draw(cx, |_| {
        waveform(PlotSamples::full([0., 1., 0.5]), 1.)
            .w(px(100.))
            .h(px(30.))
    });
    assert_eq!(
        painted_rects(wave, gpui::rgb(0xc084fc)),
        [(98., 0., 2., 30.)]
    );
}

#[test]
fn choice_tabs_can_shrink_while_control_tabs_keep_their_width() {
    let theme = Theme::default();
    let mut settings = control_tab(&theme, "Odd", true);
    let mut choice = choice_tab(&theme, "Output", true);
    assert_eq!(settings.style().background, Some(theme.surface.into()));
    assert_eq!(settings.style().flex_shrink, Some(0.));
    assert_eq!(choice.style().flex_shrink, None);
    assert_eq!(choice.style().border_widths.bottom, Some(px(2.).into()));
    assert_eq!(
        choice_tab(&theme, "Input", false).style().text.color,
        Some(theme.muted.into())
    );
}

#[gpui::test]
fn zoom_preserves_the_bar_grid_and_playhead_between_bin_edges(cx: &mut TestAppContext) {
    fn samples() -> PlotSamples<[f32; 6]> {
        PlotSamples {
            values: [0., 1., 0., 0., 0.5, 0.],
            first: 2,
            total: 10,
            start: 0.225,
            span: 0.5,
        }
    }
    let chart = draw(cx, |theme| {
        spectrum(theme, [(samples(), theme.accent)])
            .w(px(100.))
            .h(px(20.))
    });
    // A 200px strip translated by -45px. The first whole bin is at 60 - 45.
    assert_eq!(
        painted_rects(chart, Theme::default().accent),
        [(15., 0., 19., 20.), (75., 10., 19., 10.)]
    );
    let wave = draw(cx, |_| waveform(samples(), 0.5).w(px(100.)).h(px(20.)));
    assert_eq!(
        painted_rects(wave, gpui::rgb(0xc084fc)),
        [(54., 0., 2., 20.)]
    );
}

#[gpui::test]
fn scroll_thumb_insets_the_painted_area_and_widens_during_drag(cx: &mut TestAppContext) {
    let theme = Theme::default();
    let vertical = draw(cx, |theme| {
        scroll_thumb(theme, Axis::Vertical, false).h(px(40.))
    });
    assert_eq!(
        painted_rects(vertical, theme.control.blend(theme.hover)),
        [(2., 4., 4., 32.)]
    );
    let horizontal = draw(cx, |theme| {
        scroll_thumb(theme, Axis::Horizontal, true).w(px(22.))
    });
    assert_eq!(
        painted_rects(horizontal, theme.foreground),
        [(4., 0., 14., 6.)]
    );
}

#[test]
fn section_headings_and_axis_labels_use_their_own_type_styles() {
    let theme = Theme::default();
    let mut heading = navigation_heading(&theme, "Inputs");
    assert_eq!(heading.style().text.font_weight, Some(FontWeight::SEMIBOLD));
    let mut tick = axis_label(&theme, "1.0");
    assert_eq!(tick.style().text.font_size, Some(px(10.).into()));
    assert_eq!(tick.style().text.color, Some(theme.muted.into()));
}
