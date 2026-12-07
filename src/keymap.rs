//! NIRUGAME's keys: one table for what a key does and for the help overlay
//! (`?`, `F1`), so the two cannot drift apart. The suite's standard keys
//! come first; the keys NIRUGAME had before stay (`Esc` closes the window
//! when nothing else is open, as before).
use nirukit::keys::{Keymap, Standard};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum K {
    Help,
    Close,
    Quit,
    Find,
    NextView,
    PrevView,
    Rescan,
    Up,
    Down,
    Left,
    Right,
    PageUp,
    PageDown,
    Home,
    End,
    Launch,
    LaunchOther,
    Favourite,
    Grid,
    OpenNirusid,
    StopMusic,
}

pub fn table() -> Keymap<K> {
    Keymap::new()
        .standard(Standard {
            help: K::Help,
            close: K::Close,
            quit: Some(K::Quit),
            close_window: None,
            find: Some(K::Find),
        })
        // Before the key table these worked with more modifiers: they
        // stay, hidden.
        .bind("~Shift+Esc", K::Close, "")
        .bind(
            &also("~Ctrl+F", &["Shift", "Alt", "Alt+Shift"]),
            K::Find,
            "",
        )
        .bind("Tab", K::NextView, "Next tab, systems included")
        .bind("Shift+Tab", K::PrevView, "Previous tab")
        .bind(
            "F5, ~Shift+F5",
            K::Rescan,
            "Rescan the libraries and ROM folders (in Music: the SID folder)",
        )
        .section("Games")
        .bind(&also("Up", ANY), K::Up, "Select the game above")
        .bind(&also("Down", ANY), K::Down, "Select the game below")
        .bind(
            "Left, ~Shift+Left, ~Alt+Left, ~Shift+Alt+Left",
            K::Left,
            "Select to the left in the grid",
        )
        .bind(
            "Right, ~Shift+Right, ~Alt+Right, ~Shift+Alt+Right",
            K::Right,
            "Select to the right in the grid",
        )
        .bind(&also("PgUp", ANY), K::PageUp, "Up a page")
        .bind(&also("PgDn", ANY), K::PageDown, "Down a page")
        .bind(&also("Home", ANY), K::Home, "To the first game")
        .bind(&also("End", ANY), K::End, "To the last game")
        .bind(
            "Enter, ~KP_Enter",
            K::Launch,
            "Launch the game (in Music: play the track)",
        )
        .bind(
            "Shift+Enter, ~Shift+KP_Enter",
            K::LaunchOther,
            "Launch with the other launcher (RetroArch when an emulator is set)",
        )
        .bind("f, ~F", K::Favourite, "Favourite on or off")
        .bind("g, ~G", K::Grid, "Grid or list")
        .section("Music")
        .bind("n, ~N", K::OpenNirusid, "Open the track in NIRUSID")
        .bind("s, ~S", K::StopMusic, "Stop the background music")
}

/// Every set of Ctrl, Alt and Shift.
const ANY: &[&str] = &[
    "Ctrl",
    "Alt",
    "Shift",
    "Ctrl+Alt",
    "Ctrl+Shift",
    "Alt+Shift",
    "Ctrl+Alt+Shift",
];

/// `keys` and, hidden, each of them with each modifier set in `mods`: the
/// modifiers that did not change a key before the key table. An upper-case
/// letter is Shift and its key under Ctrl or Alt.
fn also(keys: &str, mods: &[&str]) -> String {
    let mut out = keys.to_string();
    for k in keys.split(',').map(str::trim).filter(|k| !k.is_empty()) {
        let k = k.trim_start_matches('~');
        let mut cs = k.chars();
        let key = match (cs.next(), cs.next()) {
            (Some(c), None) if c.is_ascii_uppercase() => {
                format!("Shift+{}", c.to_ascii_lowercase())
            }
            _ => k.to_string(),
        };
        for m in mods {
            out.push_str(&format!(", ~{m}+{key}"));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use nirukit::shell::KeyEv;

    #[test]
    fn the_key_table_is_sound() {
        let t = table();
        assert!(t.problems().is_empty(), "{:?}", t.problems());
        assert_eq!(t.keys_for(K::Find), "/, Ctrl+F");
        assert_eq!(t.keys_for(K::Help), "?, F1");
        assert_eq!(t.keys_for(K::Quit), "Ctrl+Q, Ctrl+W");
        assert_eq!(t.keys_for(K::Close), "Esc");
    }

    #[test]
    fn the_keys_from_before_the_table_still_work() {
        let t = table();
        let ev = |sym: u32, ctrl, shift, alt, ch: Option<char>| KeyEv {
            sym,
            ctrl,
            shift,
            alt,
            logo: false,
            base: ch.map_or(sym, |c| c.to_ascii_lowercase() as u32),
            ch,
        };
        assert_eq!(
            t.lookup(&ev(0xff1b, false, true, false, None)),
            Some(K::Close)
        );
        assert_eq!(
            t.lookup(&ev(0xffc2, false, true, false, None)),
            Some(K::Rescan)
        );
        assert_eq!(
            t.lookup(&ev(0x46, true, true, false, Some('F'))),
            Some(K::Find)
        );
        assert_eq!(
            t.lookup(&ev(0x66, true, false, true, Some('f'))),
            Some(K::Find)
        );
        assert_eq!(t.lookup(&ev(0xff52, true, false, false, None)), Some(K::Up));
        assert_eq!(
            t.lookup(&ev(0xff56, true, true, true, None)),
            Some(K::PageDown)
        );
        assert_eq!(
            t.lookup(&ev(0xff50, true, false, false, None)),
            Some(K::Home)
        );
        assert_eq!(
            t.lookup(&ev(0xff53, false, true, true, None)),
            Some(K::Right)
        );
        assert_eq!(
            t.lookup(&ev(0xff0d, false, true, false, None)),
            Some(K::LaunchOther)
        );
    }
}
