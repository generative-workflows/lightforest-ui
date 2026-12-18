use std::sync::Arc;

use gpui::{App, Entity, HeadlessAppContext, Render, Window, WindowHandle, px, size};

pub struct Harness<V: Render> {
    pub cx: HeadlessAppContext,
    pub window: WindowHandle<V>,
}
impl<V: Render> Harness<V> {
    pub fn new(
        width: f32,
        height: f32,
        scale: f32,
        build: impl FnOnce(&mut Window, &mut App) -> Entity<V>,
    ) -> anyhow::Result<Self> {
        let mut cx = HeadlessAppContext::with_platform(
            gpui_platform::current_platform(true).text_system(),
            Arc::new(()),
            gpui_platform::current_headless_renderer,
        );
        cx.update(crate::app::init)?;
        let window = cx.open_window(size(px(width), px(height)), build)?;
        cx.simulate_window_scale_factor_change(window.into(), scale);
        let mut stage = Self { cx, window };
        stage.draw()?;
        Ok(stage)
    }
    pub fn draw(&mut self) -> anyhow::Result<()> {
        self.cx.run_until_parked();
        self.cx
            .update_window(self.window.into(), |_, w, cx| w.draw(cx).clear(cx))?;
        Ok(())
    }
}
#[cfg(test)]
impl<V: Render> Harness<V> {
    pub fn event(&mut self, input: gpui::PlatformInput) -> anyhow::Result<()> {
        self.cx.update_window(self.window.into(), |_, w, cx| {
            w.dispatch_event(input, cx);
        })?;
        self.draw()
    }
    pub fn move_to(&mut self, x: f32, y: f32, held: bool) -> anyhow::Result<()> {
        self.event(gpui::PlatformInput::MouseMove(gpui::MouseMoveEvent {
            position: gpui::point(px(x), px(y)),
            pressed_button: held.then_some(gpui::MouseButton::Left),
            ..Default::default()
        }))
    }
    pub fn down(&mut self, x: f32, y: f32, count: usize) -> anyhow::Result<()> {
        self.move_to(x, y, false)?;
        self.event(gpui::PlatformInput::MouseDown(gpui::MouseDownEvent {
            position: gpui::point(px(x), px(y)),
            button: gpui::MouseButton::Left,
            click_count: count,
            ..Default::default()
        }))
    }
    pub fn up(&mut self, x: f32, y: f32) -> anyhow::Result<()> {
        self.event(gpui::PlatformInput::MouseUp(gpui::MouseUpEvent {
            position: gpui::point(px(x), px(y)),
            button: gpui::MouseButton::Left,
            click_count: 1,
            ..Default::default()
        }))
    }
    pub fn click(&mut self, x: f32, y: f32) -> anyhow::Result<()> {
        self.down(x, y, 1)?;
        self.up(x, y)
    }
    pub fn press(&mut self, key: &'static str) -> anyhow::Result<()> {
        let keystroke = gpui::Keystroke::parse(key)?;
        self.cx.update_window(self.window.into(), |_, w, cx| {
            w.dispatch_keystroke(keystroke, cx);
        })?;
        self.draw()
    }
}
