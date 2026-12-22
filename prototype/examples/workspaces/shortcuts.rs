//! Workspace shortcuts are host policy. Neither the layout nor the views read keys.
use gpui::{Keystroke, Modifiers};
use lightforest_ui::region::tiles::Direction;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum EditorMode {
    Prompt,
    PickRegion,
    Rename,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Command {
    Labels,
    Edit(EditorMode),
    Undo,
    Redo,
    Spawn,
    QuickSpawn,
    Duplicate,
    SpawnFloat,
    Close,
    Float,
    Fullscreen,
    FillAvailable,
    Split,
    SwapSplit,
    Balance,
    TileAll,
    FloatAll,
    Focus(Direction),
    Move(Direction),
    Resize(Direction),
    Switch(usize),
    Send(usize),
    SendSilent(usize),
    Cycle(i32),
    CycleWorkspace(i32),
    Scratch,
    ToScratch,
    Pin,
    Center,
    Pseudo,
    Overview,
    Help,
}

/// Option leaves macOS Command shortcuts alone. Alt is also available on
/// desktops where the system window manager already consumes Super.
pub fn modified(m: &Modifiers) -> bool {
    if m.platform {
        !cfg!(target_os = "macos")
    } else {
        m.alt
    }
}

pub fn command(key: &Keystroke) -> Option<Command> {
    use Command::*;

    let m = &key.modifiers;
    if key.key == "f2" && *m == Modifiers::default() {
        return Some(Edit(EditorMode::Rename));
    }
    let primary = if cfg!(target_os = "macos") {
        m.platform && !m.control
    } else {
        m.control && !m.platform
    };
    if primary && !m.alt && !m.function {
        return match key.key.as_str() {
            "z" => Some(if m.shift { Redo } else { Undo }),
            "i" => Some(Edit(if m.shift {
                EditorMode::PickRegion
            } else {
                EditorMode::Prompt
            })),
            "d" if !m.shift => Some(Duplicate),
            _ => None,
        };
    }
    if !modified(m) || m.function {
        return None;
    }

    // GPUI already removes Option from key, whereas key_char may be e.g. "ß".
    // macOS can also deliver Shift+1 as "!" with the Shift flag cleared.
    let name = key.key.as_str();
    let secondary = m.control || (m.platform && m.alt);
    if let [digit] = name.as_bytes() {
        if let b'1'..=b'9' = *digit {
            let index = usize::from(*digit - b'1');
            return Some(match (secondary, m.shift) {
                (true, _) => SendSilent(index),
                (false, true) => Send(index),
                (false, false) => Switch(index),
            });
        }
        if let Some(index) = b"!@#$%^&*(".iter().position(|ch| ch == digit) {
            return Some(if secondary {
                SendSilent(index)
            } else {
                Send(index)
            });
        }
    }

    let direction = match name {
        "left" => Some(Direction::Left),
        "right" => Some(Direction::Right),
        "up" => Some(Direction::Up),
        "down" => Some(Direction::Down),
        _ => None,
    };
    if let Some(dir) = direction {
        return match (secondary, m.shift) {
            (true, true) => None,
            (true, false) => Some(Resize(dir)),
            (false, true) => Some(Move(dir)),
            (false, false) => Some(Focus(dir)),
        };
    }

    Some(match (secondary, m.shift, name) {
        (false, false, "l") => Labels,
        (false, false, "q" | "enter") => QuickSpawn,
        (false, false, "r") => Spawn,
        (false, true, "v") => SpawnFloat,
        (false, false, "c") => Close,
        (false, false, "v") | (true, false, "space") => Float,
        (false, false, "f" | "d") => Fullscreen,
        (false, true, "f") => FillAvailable,
        (false, false, "p") => Pseudo,
        (false, true, "p") => Pin,
        (true, false, "c") => Center,
        (false, false, "j") => Split,
        (false, true, "j") => SwapSplit,
        (false, false, "b") => Balance,
        (false, false, "t") => TileAll,
        (false, true, "t") => FloatAll,
        (false, false, ";") => Resize(Direction::Left),
        (false, false, "'") => Resize(Direction::Right),
        (false, false, "`") => Cycle(1),
        (false, true, "`") | (false, false, "~") => Cycle(-1),
        (false, false, "[" | "pageup") => CycleWorkspace(-1),
        (false, false, "]" | "pagedown") => CycleWorkspace(1),
        (_, false, "s") => Scratch,
        (false, true, "s") => ToScratch,
        (false, false, "tab" | "o") => Overview,
        (false, false, "/" | "?") => Help,
        _ => return None,
    })
}

// The Metal example runs its own test harness on the main thread.
#[cfg(test)]
pub fn checks() {
    use Command::*;

    let press = |s| command(&Keystroke::parse(s).unwrap());
    for unbound in [
        "1",
        "0",
        "alt-0",
        "ctrl-v",
        "q",
        "cmd-alt-shift-left",
        "alt-escape",
    ] {
        assert_eq!(press(unbound), None);
    }
    if cfg!(target_os = "macos") {
        assert_eq!(press("cmd-q"), None);
        assert_eq!(press("cmd-alt-c"), None);
    } else {
        assert_eq!(press("super-v"), Some(Float));
        assert_eq!(press("super-alt-3"), Some(SendSilent(2)));
    }
    assert_eq!(press("alt-shift-f"), Some(FillAvailable));
    let duplicate = if cfg!(target_os = "macos") {
        "cmd-d"
    } else {
        "ctrl-d"
    };
    assert_eq!(press(duplicate), Some(Duplicate));
    assert_eq!(press("alt-d"), Some(Fullscreen));
    assert_eq!(press("alt-q"), Some(QuickSpawn));
    assert_eq!(press("alt-r"), Some(Spawn));
    assert_eq!(press("alt-shift-v"), Some(SpawnFloat));
    assert_eq!(press("alt-left"), Some(Focus(Direction::Left)));
    assert_eq!(press("alt-shift-left"), Some(Move(Direction::Left)));
    assert_eq!(press("ctrl-alt-up"), Some(Resize(Direction::Up)));
    assert_eq!(press("alt-s->ß"), Some(Scratch));
    assert_eq!(press("alt-shift-s"), Some(ToScratch));
    assert_eq!(press("alt-1"), Some(Switch(0)));
    assert_eq!(press("ctrl-alt-9"), Some(SendSilent(8)));
    for (i, symbol) in "!@#$%^&*(".chars().enumerate() {
        let mut key = Keystroke::parse("alt-1").unwrap();
        key.key = symbol.to_string();
        assert_eq!(command(&key), Some(Send(i)));
        key.modifiers.shift = true;
        key.key = (i + 1).to_string();
        assert_eq!(command(&key), Some(Send(i)));
    }
}
