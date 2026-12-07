//! The NIRUGAME window: the widget layer of NIRUKIT with the suite's help
//! overlay on top. Every key is read from the key table here (with the
//! keyboard's whole state, so `?` is `?` on any layout) and handed to the
//! app as an action; the help is painted last, over the widgets.
use crate::app::NirugameApp;
use crate::gui::canvas::Rect;
use crate::gui::shell::{App, Frame, KeyEv, Mouse, Redraw};
use crate::gui::theme::Theme;
use crate::gui::ui::Widgets;
use crate::gui::x::Pointer;
use crate::keymap::K;
use nirukit::keys::Help;
use nirukit::text::Text;
use std::time::Instant;

pub struct Window {
    pub w: Widgets<NirugameApp>,
    help: Help,
    size: (i32, i32),
    trace: bool,
}

impl Window {
    pub fn new(app: NirugameApp) -> Self {
        Window {
            w: Widgets::new(app, "NIRUGAME"),
            help: Help::default(),
            size: (0, 0),
            trace: std::env::var_os("NIRU_UI_TRACE").is_some(),
        }
    }
}

impl App for Window {
    fn prepare(&mut self, text: &mut Text, theme: &Theme) {
        // HiDPI: the widgets' text sizes follow the theme's font size, so
        // the theme they see has it times the suite's scale (at scale 1
        // nothing changes).
        let s = nirukit::look::scale();
        if s == 1.0 {
            self.w.prepare(text, theme);
        } else {
            let mut t = theme.clone();
            t.font_px *= s;
            self.w.prepare(text, &t);
        }
    }

    fn paint(&mut self, f: &mut Frame) {
        self.w.paint(f);
        let area = Rect::new(0, 0, self.size.0, self.size.1);
        self.help
            .paint(f, area, "NIRUGAME keys", &self.w.app.keymap);
    }

    fn dirty(&mut self, out: &mut Vec<Rect>) {
        self.w.dirty(out);
    }

    fn resize(&mut self, w: i32, h: i32) {
        self.size = (w, h);
        self.w.resize(w, h);
    }

    fn key(&mut self, k: &KeyEv) -> Redraw {
        // The help overlay holds every key while it is open.
        if self.help.key(k) {
            return Redraw::Full;
        }
        let act = self.w.app.keymap.lookup(k);
        // `?` types in the search field; F1 always shows the keys.
        if act == Some(K::Help) && (k.ch != Some('?') || !self.w.st.typing()) {
            self.help.show();
            if self.trace {
                eprintln!("nirugame|help|open");
            }
            return Redraw::Full;
        }
        self.w.app.act = act;
        let r = self.w.key(k);
        self.w.app.act = None;
        r
    }

    fn mouse(&mut self, m: Mouse) -> Redraw {
        if self.help.mouse(m) {
            return Redraw::Full;
        }
        self.w.mouse(m)
    }

    fn pointer(&self) -> Pointer {
        if self.help.open {
            return Pointer::Arrow;
        }
        self.w.pointer()
    }

    fn poll(&mut self) -> Redraw {
        self.w.poll()
    }

    fn next_tick(&self) -> Option<Instant> {
        self.w.next_tick()
    }

    fn tick(&mut self) -> Redraw {
        self.w.tick()
    }

    fn visible(&mut self, v: bool) {
        self.w.visible(v);
    }

    fn title(&self) -> &str {
        self.w.title()
    }

    fn wants_quit(&self) -> bool {
        self.w.wants_quit()
    }

    fn quit(&mut self) {
        App::quit(&mut self.w);
    }

    fn take_copy(&mut self) -> Option<String> {
        self.w.take_copy()
    }

    fn take_paste(&mut self) -> bool {
        self.w.take_paste()
    }

    fn pasted(&mut self, text: &str) -> Redraw {
        self.w.pasted(text)
    }
}
