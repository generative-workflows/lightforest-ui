//! Shared artwork and an independent rearrangeable shelf for the two examples.
use gpui::{ObjectFit, RenderImage};
use image::Frame;
use lightforest_ui::{
    layout::{GridMove, fitted},
    prelude::*,
    theme::glyph,
};
use std::sync::{Arc, LazyLock};

pub const CODES: [&str; 9] = [
    "010", "020", "030", "040A", "040B", "050", "060", "070", "080",
];

pub fn picture(key: usize) -> Arc<RenderImage> {
    static ART: LazyLock<[Arc<RenderImage>; 9]> = LazyLock::new(|| {
        let sheet = image::load_from_memory(include_bytes!("signal-point.png"))
            .expect("embedded Signal Point sheet is a PNG");
        let (width, height) = (sheet.width() / 3, sheet.height() / 3);
        std::array::from_fn(|i| {
            let (x, y) = (i as u32 % 3, i as u32 / 3);
            let mut pixels = sheet
                .crop_imm(x * width + 2, y * height + 2, width - 4, height - 4)
                .into_rgba8();
            for sample in pixels.pixels_mut() {
                sample.0.swap(0, 2);
            }
            Arc::new(RenderImage::new(vec![Frame::new(pixels)]))
        })
    });
    ART[key].clone()
}

pub fn outline(ui: Theme) -> Div {
    div()
        .absolute()
        .inset_0()
        .border_2()
        .border_color(rgb(ui.accent))
}

pub struct Shelf {
    order: Vec<usize>,
    selected: usize,
    swatches: bool,
}

impl Default for Shelf {
    fn default() -> Self {
        Self {
            order: (0..CODES.len()).collect(),
            selected: 2,
            swatches: false,
        }
    }
}

impl Shelf {
    fn reorder(&mut self, movement: GridMove<usize>) {
        let index = |key| self.order.iter().position(|&id| id == key);
        if let (Some(from), Some(target)) = (index(movement.key), index(movement.target))
            && from != target
        {
            let to = target + usize::from(movement.after) - usize::from(from < target);
            self.order.remove(from);
            self.order.insert(to, movement.key);
            self.selected = movement.key;
        }
    }

    pub fn view(&self, ui: Theme, model: &Entity<Self>) -> Div {
        let change = model.clone();
        let style = ui
            .choices(
                "style",
                ChoiceStyle::Segments,
                [(false, "Pictures"), (true, "Swatches")],
                &self.swatches,
                move |value, cx| {
                    change.update(cx, |s, cx| {
                        s.swatches = value;
                        cx.notify();
                    })
                },
            )
            .w(px(148.));
        let position = self
            .order
            .iter()
            .position(|&key| key == self.selected)
            .unwrap_or_default();
        let step = |name, delta: isize| {
            let target = position
                .checked_add_signed(delta)
                .and_then(|i| self.order.get(i))
                .copied();
            let model = model.clone();
            let key = self.selected;
            ui.icon_button(name, glyph(name).unwrap_or_default())
                .when(target.is_none(), |b| b.opacity(0.3))
                .when_some(target, |b, target| {
                    b.on_click(move |_, _, cx| {
                        model.update(cx, |s, cx| {
                            s.reorder(GridMove {
                                key,
                                target,
                                after: delta > 0,
                            });
                            cx.notify();
                        })
                    })
                })
        };
        let reset = model.clone();
        let toolbar = ui
            .row()
            .flex_none()
            .child(style)
            .child(div().flex_1())
            .child(step("skip-back", -1))
            .child(step("skip-forward", 1))
            .child(
                ui.icon_button("reset", glyph("reset").unwrap_or_default())
                    .on_click(move |_, _, cx| {
                        reset.update(cx, |s, cx| {
                            *s = Self::default();
                            cx.notify();
                        });
                    }),
            );
        let order = self.order.clone();
        let selected = self.selected;
        let swatches = self.swatches;
        let model = model.clone();
        let grid = fitted(move |size| {
            let width = f32::from(size.width);
            let columns = ((width / 105.) as u16).clamp(1, 3);
            let height = ((width + ui.gap) / f32::from(columns) - ui.gap) * 9. / 16.;
            let items = order
                .into_iter()
                .map(|key| {
                    let model = model.clone();
                    let colors = [
                        0x243644, 0xb66836, 0xe8bb79, 0x67868c, 0xd4d1bf, 0x9e4631, 0x364c55,
                        0x87968c, 0xd58a43,
                    ];
                    let body = if swatches {
                        div().size_full().bg(rgb(colors[key]))
                    } else {
                        ui.picture_surface(picture(key), ObjectFit::Cover)
                    };
                    let cell = div()
                        .id("cell")
                        .relative()
                        .w_full()
                        .h(px(height))
                        .child(body)
                        .when(key == selected, |el| el.child(outline(ui)))
                        .on_click(move |_, _, cx| {
                            model.update(cx, |s, cx| {
                                s.selected = key;
                                cx.notify();
                            })
                        });
                    let title = if swatches {
                        format!("#{:06X}", colors[key])
                    } else {
                        CODES[key].into()
                    };
                    (key, title, cell)
                })
                .collect::<Vec<_>>();
            ui.movable_grid("shelf", columns, items, move |movement, cx| {
                model.update(cx, |s, cx| {
                    s.reorder(movement);
                    cx.notify();
                });
            })
        });
        ui.column()
            .size_full()
            .p(px(ui.gap))
            .child(toolbar)
            .child(div().flex_1().min_h_0().child(grid))
    }
}
