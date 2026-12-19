//! Интеграция с Hyprland: положение и поведение всплывающих уведомлений,
//! рабочая область монитора с учётом панелей (reserved).

use serde_json::Value;
use std::process::Command;

/// Запущена ли программа под Hyprland.
pub fn active() -> bool {
    std::env::var_os("HYPRLAND_INSTANCE_SIGNATURE").is_some()
}

fn run(args: &[&str]) -> Option<String> {
    if !active() {
        return None;
    }
    let out = Command::new("hyprctl").args(args).output().ok()?;
    if !out.status.success() {
        return None;
    }
    Some(String::from_utf8_lossy(&out.stdout).into_owned())
}

fn lua_str(s: &str) -> String {
    format!("'{}'", s.replace('\\', "\\\\").replace('\'', "\\'"))
}

fn eval_lua(script: &str) -> Option<String> {
    run(&["repl", script])
}

/// Правило для окон уведомлений: плавающие, без фокуса и анимации.
/// Вызывается один раз при запуске, чтобы окна, созданные позже, сразу получали правило.
pub fn setup_popups() {
    if !active() {
        return;
    }
    let pattern = format!("^{}[0-9]+$", crate::popup::NOTIFY_PREFIX);
    let script = format!(
        "hl.window_rule({{ name = 'funpay-tools-popup', match = {{ title = {} }}, float = true, no_focus = true, no_initial_focus = true, no_anim = true }}); return true",
        lua_str(&pattern)
    );
    let _ = eval_lua(&script);
}

/// Reserved-области монитора (left, top, right, bottom) в логических пикселях.
pub fn reserved(monitor: &str) -> Option<(i32, i32, i32, i32)> {
    let out = run(&["-j", "monitors"])?;
    let vals: Value = serde_json::from_str(&out).ok()?;
    for m in vals.as_array()? {
        if m.get("name").and_then(|v| v.as_str()) != Some(monitor) {
            continue;
        }
        let r = m.get("reserved")?.as_array()?;
        let get = |i: usize| -> i32 {
            r.get(i)
                .and_then(|v| v.as_f64())
                .unwrap_or(0.0)
                .round() as i32
        };
        return Some((get(0), get(1), get(2), get(3)));
    }
    None
}

/// Переставить окно уведомления по физическим координатам.
/// В Hyprland 0.57 смещение окна на Wayland делается через Lua-диспатчер;
/// окно может появиться не сразу, поэтому несколько попыток в фоне.
pub fn move_window(title: &str, x: i32, y: i32) {
    if !active() {
        return;
    }
    let title = title.to_string();
    let script = format!(
        "local t = {}; for _, w in ipairs(hl.get_windows()) do if w.title == t then hl.dispatch(hl.dsp.window.move({{ window = w, x = {x}, y = {y} }})); return true end end return false",
        lua_str(&title)
    );
    let _ = std::thread::Builder::new()
        .name("funpay-popup-move".into())
        .spawn(move || {
            for _ in 0..50 {
                if let Some(out) = eval_lua(&script) {
                    if out.trim() == "true" {
                        break;
                    }
                }
                std::thread::sleep(std::time::Duration::from_millis(40));
            }
        });
}
