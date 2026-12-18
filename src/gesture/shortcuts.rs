//! Applications can install these preferences on their GPUI App.
use gpui::{App, Global, Modifiers};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Modifier {
    Shift,
    Control,
    Alt,
    Platform,
    Disabled,
}
impl Modifier {
    pub fn held(self, keys: Modifiers) -> bool {
        match self {
            Self::Shift => keys.shift,
            Self::Control => keys.control,
            Self::Alt => keys.alt,
            Self::Platform => keys.platform,
            Self::Disabled => false,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Gestures {
    pub precision: Modifier,
    pub snap: Modifier,
    pub wheel_step: Modifier,
    pub single_frame: Modifier,
    pub slip: Modifier,
}
impl Default for Gestures {
    fn default() -> Self {
        Self {
            precision: Modifier::Shift,
            snap: Modifier::Control,
            wheel_step: Modifier::Control,
            single_frame: Modifier::Shift,
            slip: Modifier::Alt,
        }
    }
}
impl Global for Gestures {}
impl Gestures {
    pub fn app(cx: &App) -> Self {
        cx.try_global::<Self>().copied().unwrap_or_default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn disabled_does_not_mean_unmodified() {
        let keys = Modifiers {
            shift: true,
            ..Default::default()
        };
        assert!(Gestures::default().single_frame.held(keys));
        assert!(!Modifier::Disabled.held(keys));
        assert!(!Modifier::Disabled.held(Modifiers::default()))
    }
}
