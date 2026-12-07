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
        .bind("Tab", K::NextView, "Next tab, systems included")
        .bind("Shift+Tab", K::PrevView, "Previous tab")
        .bind(
            "F5",
            K::Rescan,
            "Rescan the libraries and ROM folders (in Music: the SID folder)",
        )
        .section("Games")
        .bind("Up, ~Shift+Up", K::Up, "Select the game above")
        .bind("Down, ~Shift+Down", K::Down, "Select the game below")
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
        .bind(
            "PgUp, ~Shift+PgUp, ~Ctrl+PgUp, ~Alt+PgUp",
            K::PageUp,
            "Up a page",
        )
        .bind(
            "PgDn, ~Shift+PgDn, ~Ctrl+PgDn, ~Alt+PgDn",
            K::PageDown,
            "Down a page",
        )
        .bind("Home, ~Shift+Home", K::Home, "To the first game")
        .bind("End, ~Shift+End", K::End, "To the last game")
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_key_table_is_sound() {
        let t = table();
        assert!(t.problems().is_empty(), "{:?}", t.problems());
        assert_eq!(t.keys_for(K::Find), "/, Ctrl+F");
        assert_eq!(t.keys_for(K::Help), "?, F1");
        assert_eq!(t.keys_for(K::Quit), "Ctrl+Q, Ctrl+W");
        assert_eq!(t.keys_for(K::Close), "Esc");
    }
}
