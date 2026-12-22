//! Shared startup for the five standalone examples.
use gpui::{App, rgba};
use gpui_base::Theme;

pub fn init(cx: &mut App) -> anyhow::Result<()> {
    lightforest_ui::init(cx)?;
    Theme::global_mut(cx).tokens.colors.selection = rgba(0xffffff4d).into();
    Ok(())
}

pub fn run(open: impl FnOnce(&mut App) + 'static) {
    if cfg!(test) {
        return;
    }
    gpui_platform::application().run(move |cx| {
        if let Err(error) = init(cx) {
            eprintln!("Cannot open the example. {error:#}");
            cx.quit();
            return;
        }
        open(cx);
        cx.on_window_closed(|cx, _| {
            if cx.windows().is_empty() {
                cx.quit();
            }
        })
        .detach();
        cx.activate(true);
    });
}
