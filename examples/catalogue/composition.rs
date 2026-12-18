//! Exercise nested elements, identity and styling without relying on the desk's layout.
use anyhow::{Result, ensure};
use gpui::{Context, IntoElement, Window, prelude::*};
use lightforest_ui::{
    forms::ChoiceStyle,
    media::{Status, viewer},
    number::{NumberField, Range},
    theme::Theme,
};

use super::headless::Harness;

const LOCAL: u32 = 0x663344;
const EDIT: u32 = 0x114477;
const APP: u32 = 0x557733;

struct Form {
    reversed: bool,
    selected: Option<u32>,
}

impl Render for Form {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let app = Theme::app(cx);
        let local = Theme {
            field: LOCAL,
            control: EDIT,
            height: 44.,
            ..app
        };
        let mut options = [(1u32, "Item"), (2u32, "Item")];
        if self.reversed {
            options.reverse();
        }
        let owner = cx.weak_entity();
        app.surface()
            .child(local.group(
                "group",
                "Local",
                true,
                |_, _| {},
                || {
                    viewer(Status::Ready, || {
                        NumberField::new("level", Range::PERCENT, 40., 0., |_, _, _| {})
                            .theme(local)
                    })
                },
            ))
            .child(NumberField::new(
                "global",
                Range::PERCENT,
                40.,
                0.,
                |_, _, _| {},
            ))
            .child(app.choices(
                "choices",
                ChoiceStyle::Segments,
                options,
                &0,
                move |key, cx| {
                    let _ = owner.update(cx, |form, _| form.selected = Some(key));
                },
            ))
    }
}

pub fn check(scale: f32) -> Result<()> {
    let mut ui = Harness::new(240., 180., scale, |_, cx| {
        cx.set_global(Theme {
            field: APP,
            ..Default::default()
        });
        cx.new(|_| Form {
            reversed: false,
            selected: None,
        })
    })?;
    let colors = |ui: &mut Harness<Form>, local: u32| -> Result<()> {
        let image = ui.cx.capture_screenshot(ui.window.into())?;
        for (y, wanted) in [(83., local), (94., APP)] {
            let pixel = image.get_pixel((235. * scale) as u32, (y * scale) as u32);
            ensure!(
                pixel.0[..3]
                    .iter()
                    .zip(&wanted.to_be_bytes()[1..])
                    .all(|(a, b)| a.abs_diff(*b) < 8),
                "unexpected theme or height at y={y}, got {pixel:?}"
            );
        }
        Ok(())
    };
    colors(&mut ui, LOCAL)?;
    ui.down(120., 64., 2)?;
    ui.up(120., 64.)?;
    colors(&mut ui, EDIT)?;
    ui.press("escape")?;
    colors(&mut ui, LOCAL)?;

    ui.down(50., 136., 1)?;
    ui.cx.update(|cx| {
        ui.window.update(cx, |form, _, cx| {
            form.reversed = true;
            cx.notify()
        })
    })?;
    ui.draw()?;
    ui.up(50., 136.)?;
    let selected = |ui: &mut Harness<Form>| {
        ui.cx
            .update(|cx| ui.window.read_with(cx, |form, _| form.selected))
    };
    ensure!(
        selected(&mut ui)?.is_none(),
        "press jumped to a replacement option"
    );
    ui.click(50., 136.)?;
    ensure!(selected(&mut ui)? == Some(2), "fresh click after reorder");
    Ok(())
}
