// SPDX-License-Identifier: MIT
//! Calculator window: expression line, live result, keypad, programmer view and history tape.

use lbf_calc_core::{self as calc, Format, Value};
use lbf_core::{AppPaths, settings as cfg};
use lbf_i18n::tr;
use lbf_ui::font::FontKind;
use lbf_ui::layout::Rect;
use lbf_ui::listview::Align;
use lbf_ui::theme::TextColor;
use lbf_ui::window::{self, WindowSpec};
use lbf_ui::{Ctl, EditOpts, Flow, Handler, ListView, NMHDR, Win};
use serde::{Deserialize, Serialize};
use windows::Win32::Foundation::{LPARAM, LRESULT};
use windows::Win32::UI::Controls::{NM_CUSTOMDRAW, NM_DBLCLK};
use windows::Win32::UI::WindowsAndMessaging::EN_CHANGE;

const ID_INPUT: u16 = 100;
const ID_RESULT: u16 = 101;
const ID_COPY: u16 = 102;
const ID_DIGITS: u16 = 103;
const ID_MODE_BASE: u16 = 110; // 3 modes
const ID_BASES: u16 = 120; // 4 labels
const ID_HISTORY: u16 = 130;
const ID_CLEAR_HISTORY: u16 = 131;
const ID_HINT: u16 = 132;
const ID_KEY_BASE: u16 = 200;

const STANDARD: &[&str] = &["7", "8", "9", "÷", "(", ")", "4", "5", "6", "×", "^", "√", "1", "2", "3", "−", "%", "!", "0", ".", "⌫", "+", "C", "="];
const SCIENTIFIC: &[&str] = &["sin", "cos", "tan", "ln", "log", "π", "asin", "acos", "atan", "exp", "e", "mod"];
const PROGRAMMER: &[&str] = &["A", "B", "C", "D", "E", "F", "0x", "0b", "&", "|", "xor", "<<", ">>", "~", "in hex", "in bin"];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
enum Mode {
    #[default]
    Standard,
    Scientific,
    Programmer,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
struct Settings {
    mode: Mode,
    /// None = follow the UI language.
    persian_digits: Option<bool>,
    history: Vec<(String, String)>,
}

struct Ui {
    input: Ctl,
    result: Ctl,
    copy: Ctl,
    digits: Ctl,
    modes: Vec<Ctl>,
    bases: Vec<Ctl>,
    keys: Vec<(String, Ctl)>,
    history: ListView,
    clear: Ctl,
    hint: Ctl,
}

struct App {
    paths: AppPaths,
    settings: Settings,
    ui: Option<Ui>,
    last: Option<Value>,
    initial: String,
}

pub fn run(paths: AppPaths, initial: String) {
    let settings: Settings = cfg::load(&paths.settings_file());
    let app = App { paths, settings, ui: None, last: None, initial };
    let spec = WindowSpec {
        class: "LBF.Calc.Main".into(),
        title: tr("app-title"),
        width: 460,
        height: 660,
        min_width: 360,
        min_height: 480,
        accept_files: false,
        main: true,
        popup: false,
    };
    if let Ok(w) = window::create(spec, Box::new(app)) {
        window::show(w);
        lbf_ui::run();
    }
}

impl App {
    fn ui(&self) -> &Ui {
        self.ui.as_ref().expect("created")
    }

    fn format(&self) -> Format {
        let fa = lbf_i18n::lang() == "fa";
        Format { persian_digits: self.settings.persian_digits.unwrap_or(fa), group_thousands: true, persian_names: fa }
    }

    fn save(&self) {
        let _ = cfg::save(&self.paths.settings_file(), &self.settings);
    }

    fn recalc(&mut self) {
        let text = self.ui().input.text();
        let f = self.format();
        let ui = self.ui.as_ref().expect("created");
        match calc::evaluate(&text) {
            Ok(v) => {
                ui.result.set_text(&format!("= {}", calc::format_value(&v, f)));
                ui.result.set_color(None);
                // Programmer view: integer results in four bases.
                let int = match &v {
                    Value::Num(n) => {
                        let x = n.to_f64();
                        (x.fract() == 0.0 && x.abs() < 9.0e18).then_some(x as i64)
                    }
                    _ => None,
                };
                let lines = match int {
                    Some(i) => vec![format!("HEX  {i:X}"), format!("DEC  {i}"), format!("OCT  {i:o}"), format!("BIN  {i:b}")],
                    None => vec![String::new(); 4],
                };
                for (l, s) in ui.bases.iter().zip(lines) {
                    l.set_text(&s);
                }
                self.last = Some(v);
            }
            Err(e) => {
                let msg = if text.trim().is_empty() { String::new() } else { format!("… {e}") };
                ui.result.set_text(&msg);
                ui.result.set_color(Some(TextColor::Muted));
                for l in &ui.bases {
                    l.set_text("");
                }
                self.last = None;
            }
        }
    }

    fn commit(&mut self) {
        let text = self.ui().input.text();
        let Some(v) = &self.last else { return };
        let r = calc::format_value(v, Format { group_thousands: false, ..self.format() });
        self.settings.history.insert(0, (text, r.clone()));
        self.settings.history.truncate(200);
        self.save();
        self.fill_history();
        // Continue from the result (plain digits so it can be edited).
        let plain = calc::format_value(v, Format::default());
        let next = if matches!(v, Value::Num(_)) { plain } else { r };
        let ui = self.ui();
        ui.input.set_text(&next);
        ui.input.select_all();
    }

    fn fill_history(&self) {
        let Some(ui) = &self.ui else { return };
        ui.history.clear();
        for (e, r) in &self.settings.history {
            ui.history.push_row(&[&lbf_i18n::ltr(e), &r.to_string()]);
        }
    }

    fn press(&mut self, w: Win, key: &str) {
        let ui = self.ui();
        let cur = ui.input.text();
        let new = match key {
            "C" if self.settings.mode != Mode::Programmer || cur.is_empty() => String::new(),
            "⌫" => {
                let mut c = cur.clone();
                c.pop();
                c
            }
            "=" => {
                self.commit();
                return;
            }
            "√" => format!("{cur}sqrt("),
            "π" => format!("{cur}pi"),
            "sin" | "cos" | "tan" | "ln" | "log" | "asin" | "acos" | "atan" | "exp" => format!("{cur}{key}("),
            "mod" | "xor" | "in hex" | "in bin" => format!("{cur} {key} "),
            k => format!("{cur}{k}"),
        };
        ui.input.set_text(&new);
        ui.input.focus();
        // Caret to the end.
        // SAFETY: EM_SETSEL on our own edit.
        unsafe {
            let n = new.encode_utf16().count();
            windows::Win32::UI::WindowsAndMessaging::SendMessageW(ui.input.0, 0x00B1, Some(windows::Win32::Foundation::WPARAM(n)), Some(LPARAM(n as isize)));
        }
        let _ = w;
    }

    fn rebuild_keys(&mut self, w: Win) {
        let Some(ui) = &mut self.ui else { return };
        for (_, c) in ui.keys.drain(..) {
            c.destroy();
        }
        let mut labels: Vec<&str> = Vec::new();
        match self.settings.mode {
            Mode::Standard => {}
            Mode::Scientific => labels.extend(SCIENTIFIC),
            Mode::Programmer => labels.extend(PROGRAMMER),
        }
        labels.extend(STANDARD);
        for (i, l) in labels.iter().enumerate() {
            let c = Ctl::button(w, ID_KEY_BASE + i as u16, l);
            ui.keys.push((l.to_string(), c));
        }
        for (i, m) in ui.modes.iter().enumerate() {
            m.set_font_kind(w.dpi(), if i == self.settings.mode as usize { FontKind::Bold } else { FontKind::Normal });
        }
        for b in &ui.bases {
            b.show(self.settings.mode == Mode::Programmer);
        }
        let r = w.client_rect();
        self.layout(w, r);
    }
}

impl Handler for App {
    fn on_create(&mut self, w: Win) {
        let input = Ctl::edit(w, ID_INPUT, &self.initial, EditOpts::default());
        input.set_font_kind(w.dpi(), FontKind::Heading);
        input.set_ltr();
        input.set_cue(&tr("input-cue"));
        lbf_ui::controls::forward_nav_keys(input, lbf_ui::WM_TOOL + 1);
        let result = Ctl::label(w, ID_RESULT, "");
        result.set_font_kind(w.dpi(), FontKind::Heading);
        let modes =
            ["mode-standard", "mode-scientific", "mode-programmer"].iter().enumerate().map(|(i, k)| Ctl::button(w, ID_MODE_BASE + i as u16, &tr(k))).collect();
        let bases = (0..4)
            .map(|i| {
                let l = Ctl::label(w, ID_BASES + i, "");
                l.set_font_kind(w.dpi(), FontKind::Mono);
                l
            })
            .collect();
        let history = ListView::create(w, ID_HISTORY);
        history.set_columns(&[(tr("col-expression"), w.s(250), Align::Start), (tr("col-result"), w.s(150), Align::End)]);
        let fa = lbf_i18n::lang() == "fa";
        let hint = Ctl::label(w, ID_HINT, &tr("hint"));
        hint.set_color(Some(TextColor::Muted));
        self.ui = Some(Ui {
            input,
            result,
            copy: Ctl::button(w, ID_COPY, &tr("copy")),
            digits: Ctl::checkbox(w, ID_DIGITS, &tr("persian-digits"), self.settings.persian_digits.unwrap_or(fa)),
            modes,
            bases,
            keys: vec![],
            history,
            clear: Ctl::button(w, ID_CLEAR_HISTORY, &tr("clear-history")),
            hint,
        });
        self.recalc();
        self.ui().input.focus();
        // Keypad and history right after the window is on screen (keeps start-up fast).
        w.handle().signal(lbf_ui::WM_TOOL + 2, 0);
    }

    fn on_app(&mut self, w: Win, msg: u32, _wparam: windows::Win32::Foundation::WPARAM, _lparam: LPARAM) {
        if msg == lbf_ui::WM_TOOL + 2 {
            self.fill_history();
            self.rebuild_keys(w);
        }
    }

    fn layout(&mut self, w: Win, client: Rect) {
        let Some(ui) = &self.ui else { return };
        let mut f = Flow::new(client, w.dpi(), 12, 6);
        let lh = f.line_h();
        let rest = f.remaining();
        f.place_edit(&ui.input, rest);
        f.newline();
        let cw = ui.copy.preferred_width() + f.s(20);
        let rw = f.remaining() - cw - f.gap;
        f.place(&ui.result, rw, f.s(34));
        f.place(&ui.copy, cw, lh);
        f.newline();
        if self.settings.mode == Mode::Programmer {
            for b in &ui.bases {
                f.place_fill(b, f.s(18));
                f.newline();
            }
        }
        for m in &ui.modes {
            f.place_auto(m);
        }
        let dw = ui.digits.preferred_width() + f.s(8);
        f.place(&ui.digits, dw, lh);
        f.newline();
        // Keypad: 6 columns.
        let cols = 6;
        let kw = (f.remaining() - f.gap * (cols - 1)) / cols;
        let kh = f.s(36);
        // The keypad keeps its usual left-to-right arrangement in RTL languages too.
        let rtl = lbf_i18n::is_rtl();
        for row in ui.keys.chunks(cols as usize) {
            let order: Vec<&(String, Ctl)> = if rtl { row.iter().rev().collect() } else { row.iter().collect() };
            if rtl && row.len() < cols as usize {
                f.x += (kw + f.gap) * (cols - row.len() as i32);
            }
            for (_, k) in order {
                f.place(k, kw, kh);
            }
            f.newline();
        }
        f.newline();
        let hist_h = (client.h - f.y - lh * 2 - f.gap * 2 - f.s(12)).max(f.s(60));
        f.place_fill(&ui.history.ctl(), hist_h);
        f.newline();
        f.place_auto(&ui.clear);
        f.newline();
        f.place_fill(&ui.hint, lh);
    }

    fn on_command(&mut self, w: Win, id: u16, code: u16) {
        match id {
            ID_INPUT if code == EN_CHANGE as u16 => self.recalc(),
            1 => self.commit(),
            2 => {
                self.ui().input.set_text("");
            }
            ID_COPY => {
                if let Some(v) = &self.last {
                    lbf_win::clipboard::set_text(Some(w.hwnd), &calc::format_value(v, Format { group_thousands: false, ..self.format() }));
                }
            }
            ID_DIGITS => {
                self.settings.persian_digits = Some(self.ui().digits.checked());
                self.save();
                self.recalc();
            }
            ID_CLEAR_HISTORY => {
                self.settings.history.clear();
                self.save();
                self.fill_history();
            }
            id if (ID_MODE_BASE..ID_MODE_BASE + 3).contains(&id) => {
                self.settings.mode = [Mode::Standard, Mode::Scientific, Mode::Programmer][(id - ID_MODE_BASE) as usize];
                self.save();
                self.rebuild_keys(w);
            }
            id if id >= ID_KEY_BASE => {
                if let Some(k) = self.ui().keys.get((id - ID_KEY_BASE) as usize).map(|(l, _)| l.clone()) {
                    self.press(w, &k);
                }
            }
            _ => {}
        }
    }

    fn on_notify(&mut self, _w: Win, nm: &NMHDR, lparam: LPARAM) -> Option<LRESULT> {
        if nm.idFrom != ID_HISTORY as usize {
            return None;
        }
        let ui = self.ui.as_ref()?;
        match nm.code {
            NM_CUSTOMDRAW => Some(ui.history.custom_draw(lparam, None)),
            NM_DBLCLK => {
                if let Some((e, _)) = ui.history.selected().first().and_then(|i| self.settings.history.get(*i as usize)) {
                    ui.input.set_text(e);
                    ui.input.focus();
                }
                Some(LRESULT(0))
            }
            _ => None,
        }
    }
}
