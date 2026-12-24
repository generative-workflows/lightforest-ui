use crate::pictures::CODES;
use gpui::{Context, Task};
use std::time::Duration;

pub const FPS: u32 = 24;

pub struct Edit {
    pub holds: [u32; CODES.len()],
    pub selected: usize,
    pub frame: u32,
    pub rolling: bool,
    pub comparing: bool,
    pub playback: Option<Task<()>>,
}

impl Default for Edit {
    fn default() -> Self {
        let mut edit = Self {
            holds: [36, 18, 24, 16, 8, 12, 28, 20, 30],
            selected: 2,
            frame: 0,
            rolling: false,
            comparing: false,
            playback: None,
        };
        edit.frame = edit.start(edit.selected);
        edit
    }
}

impl Edit {
    pub fn start(&self, key: usize) -> u32 {
        self.holds[..key].iter().sum()
    }

    pub fn total(&self) -> u32 {
        self.start(self.holds.len())
    }

    pub fn current(&self) -> usize {
        let mut end = 0;
        self.holds
            .iter()
            .position(|hold| {
                end += hold;
                self.frame < end
            })
            .expect("playhead stays within the edit")
    }

    pub fn seek(&mut self, frame: u32) {
        self.playback = None;
        self.comparing = false;
        self.frame = frame.min(self.total() - 1);
    }

    pub fn select(&mut self, key: usize) {
        self.selected = key;
        self.seek(self.start(key));
    }

    pub fn can_adjust(&self, delta: i32) -> bool {
        let i = self.selected;
        self.holds[i].saturating_add_signed(delta) > 0
            && if self.rolling {
                self.holds
                    .get(i + 1)
                    .is_some_and(|next| next.saturating_add_signed(-delta) > 0)
            } else {
                self.total().saturating_add_signed(delta) <= 480
            }
    }

    pub fn adjust(&mut self, delta: i32) {
        if !self.can_adjust(delta) {
            return;
        }
        let i = self.selected;
        self.holds[i] = self.holds[i].saturating_add_signed(delta);
        if self.rolling {
            self.holds[i + 1] = self.holds[i + 1].saturating_add_signed(-delta);
        }
        self.select(i);
    }

    pub fn toggle(&mut self, cx: &mut Context<Self>) {
        cx.notify();
        if self.playback.take().is_some() {
            return;
        }
        self.comparing = false;
        if self.frame == self.total() - 1 {
            self.frame = 0;
        }
        let first = self.frame;
        let start = cx.background_executor().now();
        self.playback = Some(cx.spawn(async move |owner, cx| {
            loop {
                cx.background_executor()
                    .timer(Duration::from_millis(16))
                    .await;
                let elapsed = cx.background_executor().now() - start;
                let frame = first + (elapsed.as_secs_f64() * f64::from(FPS)) as u32;
                let playing = owner.update(cx, |s, cx| {
                    if frame >= s.total() {
                        s.seek(s.total() - 1);
                        cx.notify();
                        return false;
                    }
                    if frame != s.frame {
                        s.frame = frame;
                        cx.notify();
                    }
                    true
                });
                if !matches!(playing, Ok(true)) {
                    break;
                }
            }
        }));
    }
}
