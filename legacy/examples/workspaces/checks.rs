use image::RgbaImage;
use lightforest_ui::prelude::*;

use super::{Harness, Page, Result, Workspaces};
use crate::{HEIGHT, WIDTH};

pub fn run() -> Result<()> {
    super::viewer_checks::run()?;
    defaults()?;
    compact_control_wrap()?;
    narrow_window()?;
    desktop()?;
    for scale in [1., 1.25, 2.] {
        interactions(scale)?;
        println!("Workspace gestures passed at {scale}x");
    }
    Ok(())
}

struct Probe([usize; 2]);

impl Render for Probe {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let ui = Theme::app(cx);
        let local = Theme {
            field: 0x334455,
            ..ui.scaled(0.5)
        };
        ui.panel()
            .child(ui.row().children((0..2).map(|i| {
                button("Tap")
                    .id(i)
                    .on_click(cx.listener(move |s, _, _, cx| {
                        s.0[i] += 1;
                        cx.notify();
                    }))
            })))
            .child(local.action("small", "Small"))
            .child(ui.action("custom", "Custom").bg(rgb(0x615141)))
    }
}

fn defaults() -> Result<()> {
    let mut h = Harness::new(220., 190., 1., |_, cx| {
        assert_eq!(Theme::app(cx), Theme::default());
        cx.set_global(Theme {
            field: 0x404040,
            height: 40.,
            gap: 6.,
            ..Theme::default()
        });
        cx.new(|_| Probe([0, 0]))
    })?;
    let picture = h.cx.capture_screenshot(h.window.into())?;
    let color = |x, y| picture.get_pixel(x, y).0;
    // Four gaps of panel padding, a 40px action, three gaps, a half-size action.
    // Measure height on the straight edge. The detached action has rounded corners.
    assert_eq!(color(25, 24), color(23, 24));
    assert_eq!(color(35, 24), [64, 64, 64, 255]);
    assert_eq!(color(35, 63), color(35, 24));
    assert_ne!(color(35, 64), color(35, 24));
    assert_eq!(color(35, 82), [51, 68, 85, 255]);
    assert_eq!(color(35, 101), color(35, 82));
    assert_ne!(color(35, 102), color(35, 82));
    assert_eq!(color(35, 121), [97, 81, 65, 255]);
    h.down(35., 40., 1)?;
    h.up(95., 40.)?;
    h.click(95., 40.)?;
    assert_eq!(
        h.cx.update(|cx| h.window.read_with(cx, |s, _| s.0))?,
        [0, 1]
    );
    println!("Theme defaults, local scale, element overrides and repeated IDs passed");
    Ok(())
}

fn compact_control_wrap() -> Result<()> {
    struct Controls;

    impl Render for Controls {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let ui = Theme::app(cx);
            let stack = |width| {
                let input = ui.control_input(div().bg(rgb(0xff00ff)));
                ui.control_stack()
                    .w(px(width))
                    .child(ui.control_row("Gain", input))
            };
            ui.surface().child(stack(200.)).child(stack(199.))
        }
    }

    let mut h = Harness::new(220., 110., 1., |_, cx| cx.new(|_| Controls))?;
    let picture = h.cx.capture_screenshot(h.window.into())?;
    let input = |x, y| picture.get_pixel(x, y).0 == [255, 0, 255, 255];
    // A 64px label, 4px gap and 116px input fit exactly between 8px insets.
    assert!(!input(75, 20) && input(76, 20) && input(191, 20) && !input(192, 20));
    // One pixel narrower, the input moves below the label and fills the row.
    assert!(!input(100, 54));
    assert!(!input(7, 80) && input(8, 80) && input(190, 80) && !input(191, 80));
    Ok(())
}

fn check_sidebar(h: &mut Harness<Workspaces>) -> Result<()> {
    let state = |h: &mut Harness<Workspaces>| {
        h.cx.update(|cx| {
            h.window.read_with(cx, |s, cx| {
                (s.navigation.read(cx).sidebar(), s.current(cx).entity_id())
            })
        })
    };
    assert!(!state(h)?.0.open);
    h.click(27., 76.)?;
    let initial = state(h)?;
    assert!(initial.0.open);
    h.click(27., 76.)?;
    assert!(!state(h)?.0.open);
    h.down(54., 210., 1)?;
    h.move_to(65., 210., true)?;
    assert!(state(h)?.0.open);
    h.press("escape")?;
    h.up(65., 210.)?;
    assert!(!state(h)?.0.open);
    h.click(27., 76.)?;
    assert_eq!(state(h)?, initial);

    h.down(310., 210., 1)?;
    h.move_to(450., 210., true)?;
    assert!(state(h)?.0.width > initial.0.width);
    h.move_to(65., 210., true)?;
    assert!(!state(h)?.0.open);
    h.up(65., 210.)?;
    h.click(27., 76.)?;
    assert_eq!(state(h)?, initial);
    h.click(27., 76.)?;
    Ok(())
}

// Opening global tools in a small window temporarily constrains the right
// region. Closing the drawer should recover its previous width and controls.
fn narrow_window() -> Result<()> {
    let mut h = Harness::new(800., 510., 1., Workspaces::new)?;
    let settings = |h: &mut Harness<Workspaces>| -> Result<RgbaImage> {
        let image = h.cx.capture_screenshot(h.window.into())?;
        Ok(image::imageops::crop_imm(&image, 425, 15, 360, 480).to_image())
    };
    h.down(526., 220., 1)?;
    h.move_to(380., 220., true)?;
    h.up(380., 220.)?;
    let expanded = settings(&mut h)?;
    h.click(27., 76.)?;
    assert!(settings(&mut h)? != expanded);
    h.click(27., 76.)?;
    assert!(settings(&mut h)? == expanded);
    Ok(())
}

// Moving a dial horizontally can round a few antialiased edge pixels differently.
fn same_controls(a: &RgbaImage, b: &RgbaImage) {
    assert_eq!(a.dimensions(), b.dimensions());
    let changed = a.pixels().zip(b.pixels()).filter(|(x, y)| x != y).count();
    assert!(
        changed * 1000 < a.pixels().len(),
        "{changed} control pixels changed"
    );
}

// The extra width on a desktop belongs to the spectrum. The controls keep
// their spacing, even while browsing files.
fn desktop() -> Result<()> {
    let controls = |w: f32, h: f32, split: u32| -> Result<RgbaImage> {
        let mut app = Harness::new(w, h, 1., Workspaces::new)?;
        let capture = |app: &mut Harness<Workspaces>| -> Result<RgbaImage> {
            let frame = app.cx.capture_screenshot(app.window.into())?;
            Ok(image::imageops::crop_imm(&frame, split, 36, 248, 64).to_image())
        };
        let fields = capture(&mut app)?;
        app.click(27., 76.)?;
        assert!(capture(&mut app)? == fields);
        Ok(fields)
    };
    let compact = controls(1200., 600., 932)?;
    let wide = controls(1920., 1080., 1540)?;
    same_controls(&compact, &wide);
    Ok(())
}

fn interactions(scale: f32) -> Result<()> {
    let mut h = Harness::new(WIDTH, HEIGHT, scale, Workspaces::new)?;
    check_sidebar(&mut h)?;
    let capture =
        |stage: &mut Harness<Workspaces>| stage.cx.capture_screenshot(stage.window.into());
    let crop = |image: &RgbaImage, x: f32, y: f32, w: f32, h: f32| {
        image::imageops::crop_imm(
            image,
            (x * scale) as u32,
            (y * scale) as u32,
            (w * scale) as u32,
            (h * scale) as u32,
        )
        .to_image()
    };
    let wave = |image: &RgbaImage| crop(image, 370., 105., 380., 200.);
    let bars = |image: &RgbaImage| crop(image, 938., 380., 245., 180.);
    // Compare the controls relative to the leading edge of the settings pane.
    // Widening it by 152px should move the group intact, including its labels.
    let fields = |image: &RgbaImage, x, height| crop(image, x, 36., 248., height);
    let check_width = |h: &mut Harness<Workspaces>, height| -> Result<()> {
        let initial = capture(h)?;
        h.down(926., 210., 1)?;
        h.move_to(774., 210., true)?;
        let wide = capture(h)?;
        let a = fields(&initial, 932., height);
        let b = fields(&wide, 780., height);
        same_controls(&a, &b);

        h.press("escape")?;
        h.up(774., 210.)?;
        Ok(())
    };
    let first = capture(&mut h)?;
    let settings = |im: &RgbaImage| crop(im, 930., 10., 260., 580.);
    let preview = |im: &RgbaImage| crop(im, 72., 440., 212., 125.);
    let queue = |im: &RgbaImage| crop(im, 65., 54., 235., 68.);
    // Inspection is local and transient, including when crossing two plots.
    let header = |im: &RgbaImage| crop(im, 66., 13., 206., 44.);
    let spectrum = |im: &RgbaImage| crop(im, 938., 120., 210., 48.);
    h.move_to(415., 280., false)?;
    let sample = capture(&mut h)?;
    assert!(header(&sample) != header(&first));
    assert!(settings(&sample) == settings(&first));
    h.move_to(468., 280., false)?;
    assert!(header(&capture(&mut h)?) != header(&sample));
    h.move_to(1100., 234., false)?;
    let bin = capture(&mut h)?;
    assert!(header(&bin) == header(&first) && spectrum(&bin) != spectrum(&first));
    h.event(gpui::PlatformInput::MouseExited(Default::default()))?;
    assert!(spectrum(&capture(&mut h)?) == spectrum(&first));
    // A global selection is independent of the active editor and its settings.
    h.click(27., 76.)?;
    let files = capture(&mut h)?;
    assert!(settings(&files) == settings(&first));
    h.click(151., 113.)?;
    h.move_to(28., 240., false)?;
    let dusk = capture(&mut h)?;
    assert!(preview(&files) != preview(&dusk));
    h.click(986., 18.)?;
    h.move_to(28., 240., false)?;
    let changed = capture(&mut h)?;
    assert!(wave(&changed) != wave(&dusk));
    assert!(preview(&changed) == preview(&dusk));
    h.click(1180., 18.)?;
    h.move_to(28., 240., false)?;
    assert!(wave(&capture(&mut h)?) == wave(&dusk));
    h.click(27., 526.)?;
    let in_color = capture(&mut h)?;
    assert!(settings(&in_color) != settings(&first));
    assert!(preview(&in_color) == preview(&dusk));
    h.click(27., 121.)?;
    let queued = capture(&mut h)?;
    h.click(267., 70.)?;
    h.move_to(28., 240., false)?;
    let cancelled = capture(&mut h)?;
    assert!(queue(&cancelled) != queue(&queued));
    assert!(settings(&cancelled) == settings(&in_color));
    h.click(27., 480.)?;
    assert!(queue(&capture(&mut h)?) == queue(&cancelled));
    h.click(27., 76.)?;
    assert!(preview(&capture(&mut h)?) == preview(&dusk));
    h.click(27., 76.)?;
    assert!(wave(&capture(&mut h)?) == wave(&first));
    // A single view starts at the top of its region, with no tab above it.
    h.down(370., 32., 1)?;
    h.move_to(405., 76., true)?;
    assert!(!h.cx.update(|cx| cx.has_active_drag()));
    h.up(405., 76.)?;
    // The dial, label and numeric readout all scrub the same parameter.
    for (x, y) in [(951., 54.), (983., 49.), (983., 61.)] {
        h.down(x, y, 1)?;
        h.move_to(x, y + 65., true)?;
        let preview = capture(&mut h)?;
        assert!(wave(&preview) != wave(&first) && bars(&preview) != bars(&first));
        h.press("escape")?;
        h.up(x, y + 65.)?;
        assert!(wave(&capture(&mut h)?) == wave(&first));
    }
    // Phase only changes the waveform. Its neighbour must stay untouched.
    h.down(1078., 86., 1)?;
    h.up(1078., 60.)?;
    let shifted = capture(&mut h)?;
    assert!(wave(&shifted) != wave(&first) && bars(&shifted) == bars(&first));
    h.click(1180., 18.)?;
    h.click(986., 18.)?;
    let edited = wave(&capture(&mut h)?);
    assert!(edited != wave(&first));

    h.click(27., 526.)?;
    assert!(h.cx.update(|cx| {
        h.window
            .read_with(cx, |s, cx| s.navigation.read(cx).page() == Page::Color)
    })?);
    check_width(&mut h, 64.)?;
    let color = capture(&mut h)?;
    h.move_to(653., 190., false)?;
    let pixel = capture(&mut h)?;
    assert!(header(&pixel) != header(&color));
    h.move_to(273., 190., false)?;
    assert!(header(&capture(&mut h)?) != header(&pixel));
    // The overlay must pass the mouse press through to the wipe.
    h.down(81., 20., 1)?;
    h.move_to(360., 20., true)?;
    let moved = capture(&mut h)?;
    assert!(crop(&color, 395., 135., 66., 170.) != crop(&moved, 395., 135., 66., 170.));
    h.press("escape")?;
    h.up(360., 20.)?;
    h.down(508., 290., 1)?;
    h.up(657., 290.)?;
    assert!(
        crop(&color, 534., 180., 100., 170.) != crop(&capture(&mut h)?, 534., 180., 100., 170.)
    );
    h.click(1152., 18.)?;
    assert!(crop(&color, 352., 200., 60., 90.) != crop(&capture(&mut h)?, 352., 200., 60., 90.));
    // After swapping, Dusk is the first source. Its distribution differs from Dawn.
    h.click(949., 18.)?;
    assert!(
        crop(&color, 972., 140., 190., 315.) != crop(&capture(&mut h)?, 972., 140., 190., 315.)
    );
    // Comparison opens in Fit. Fill covers the matte, and Fit restores it.
    let sky = |frame: &RgbaImage| crop(frame, 520., 16., 12., 12.);
    let matte = |frame: &RgbaImage| sky(frame).pixels().all(|p| p.0 == [10, 10, 10, 255]);
    assert!(matte(&color));
    h.click(1134., 85.)?;
    let wipe = capture(&mut h)?;
    assert!(!matte(&wipe));
    h.click(1134., 53.)?;
    assert!(crop(&wipe, 350., 155., 200., 40.) != crop(&capture(&mut h)?, 350., 155., 200., 40.));
    h.click(1044., 85.)?;
    assert!(matte(&capture(&mut h)?));
    h.move_to(28., 240., false)?;
    let color_settings = capture(&mut h)?;
    h.click(27., 572.)?;
    check_width(&mut h, 96.)?;
    let before = capture(&mut h)?;
    h.move_to(329., 276., false)?;
    let point = capture(&mut h)?;
    assert!(header(&point) != header(&before));
    h.move_to(130., 180., false)?;
    assert!(header(&capture(&mut h)?) == header(&before));
    h.click(954., 18.)?;
    let after = capture(&mut h)?;
    assert!(crop(&before, 270., 180., 450., 290.) != crop(&after, 270., 180., 450., 290.));
    assert!(crop(&before, 972., 130., 200., 240.) != crop(&after, 972., 130., 200., 240.));

    h.down(1030., 85., 1)?;
    h.up(1120., 85.)?;
    let turn = capture(&mut h)?;
    assert!(crop(&turn, 270., 180., 450., 290.) != crop(&after, 270., 180., 450., 290.));
    assert!(crop(&turn, 972., 130., 200., 240.) == crop(&after, 972., 130., 200., 240.));
    h.click(27., 480.)?;
    assert!(wave(&capture(&mut h)?) == edited);
    h.click(1180., 18.)?;
    assert!(wave(&capture(&mut h)?) == wave(&first));
    // Resize settings independently. Escape restores the previous split.
    check_width(&mut h, 64.)?;
    assert!(wave(&capture(&mut h)?) == wave(&first));
    h.down(926., 210., 1)?;
    h.move_to(774., 210., true)?;
    h.up(774., 210.)?;
    let wide = capture(&mut h)?;
    assert!(wave(&wide) != wave(&first));
    h.click(27., 526.)?;
    let color_again = capture(&mut h)?;
    assert!(fields(&color_again, 932., 64.) == fields(&color_settings, 932., 64.));
    h.click(27., 480.)?;
    assert!(wave(&capture(&mut h)?) == wave(&wide));
    // A wider region keeps the hit rows compact.
    h.down(880., 54., 1)?;
    h.move_to(880., 94., true)?;
    h.up(880., 94.)?;
    assert!(wave(&capture(&mut h)?) != wave(&wide));
    h.click(1180., 18.)?;
    assert!(wave(&capture(&mut h)?) == wave(&wide));

    // Extra height goes below the knobs. Dragging there must leave the sound alone.
    h.down(1060., 110., 1)?;
    h.move_to(1060., 210., true)?;
    h.up(1060., 210.)?;
    let tall = capture(&mut h)?;
    assert!(bars(&tall) != bars(&wide));
    assert!(wave(&tall) == wave(&wide));
    assert!(fields(&wide, 780., 64.) == fields(&tall, 780., 64.));
    h.down(805., 180., 1)?;
    h.up(805., 140.)?;
    assert!(wave(&capture(&mut h)?) == wave(&tall));
    h.down(921., 85., 1)?;
    h.up(921., 55.)?;
    let phase = capture(&mut h)?;
    assert!(wave(&phase) != wave(&tall) && bars(&phase) == bars(&tall));
    h.click(1180., 18.)?;
    h.click(27., 526.)?;
    h.click(27., 480.)?;
    let restored = capture(&mut h)?;
    assert!(wave(&restored) == wave(&tall) && bars(&restored) == bars(&tall));
    Ok(())
}
