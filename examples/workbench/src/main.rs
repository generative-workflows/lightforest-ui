use gpui::{
    AppContext, Context, IntoElement, ParentElement, Render, Styled, Window, WindowOptions, div,
    rgb,
};

struct Workbench;

impl Render for Workbench {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap_2()
            .bg(rgb(0x161616))
            .text_color(rgb(0xfafafa))
            .child("Lightforest Workbench")
            .child(
                div()
                    .text_sm()
                    .text_color(rgb(0xababab))
                    .child("No examples yet"),
            )
    }
}

fn main() {
    gpui_platform::application().run(|cx| {
        let window = cx.open_window(WindowOptions::default(), |window, cx| {
            window.set_window_title("Lightforest Workbench");
            cx.new(|_| Workbench)
        });
        cx.on_window_closed(|cx, _| {
            if cx.windows().is_empty() {
                cx.quit();
            }
        })
        .detach();
        cx.spawn(async move |cx| match window.await {
            Ok(_) => cx.update(|cx| cx.activate(true)),
            Err(error) => {
                eprintln!("Could not open Workbench. {error:#}");
                cx.update(|cx| cx.quit());
            }
        })
        .detach();
    });
}
