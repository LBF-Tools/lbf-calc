// SPDX-License-Identifier: MIT
//! LBF Calc — type a calculation and see the result live: exact decimals, units, bases, calendar dates.
#![windows_subsystem = "windows"]

mod gui;

use lbf_core::{AppPaths, CommonSettings, ToolInfo, settings as cfg};

pub const TOOL: ToolInfo = ToolInfo { id: "calc", name: "LBF Calc", version: env!("CARGO_PKG_VERSION") };
pub const FTL: &[(&str, &str)] = &[("en", include_str!("../i18n/en/lbfcalc.ftl")), ("fa", include_str!("../i18n/fa/lbfcalc.ftl"))];

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let paths = AppPaths::new(TOOL.id);
    let mut common: CommonSettings = cfg::load(&paths.common_file);
    if let Ok(l) = std::env::var("LBF_LANG") {
        common.language = Some(l);
    }
    match std::env::var("LBF_THEME").as_deref() {
        Ok("dark") => common.theme = lbf_core::ThemePref::Dark,
        Ok("light") => common.theme = lbf_core::ThemePref::Light,
        _ => {}
    }
    lbf_i18n::init(FTL, common.language.as_deref());
    lbf_core::crash::install(TOOL, &paths);
    let _com = lbf_win::com::ComGuard::sta();
    lbf_ui::init(common.theme);
    gui::run(paths, args.join(" "));
}
