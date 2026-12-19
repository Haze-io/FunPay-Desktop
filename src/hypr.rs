//! Интеграция с Hyprland: положение и поведение всплывающих уведомлений,
//! рабочая область монитора с учётом панелей (reserved).

use serde_json::Value;
use std::collections::HashMap;
use std::process::Command;
use std::sync::mpsc::{self, RecvTimeoutError};
use std::sync::OnceLock;
use std::time::{Duration, Instant};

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

struct Move {
    x: i32,
    y: i32,
    until: Instant,
}

fn move_loop(rx: mpsc::Receiver<(String, i32, i32)>) {
    let mut pending: HashMap<String, Move> = HashMap::new();
    loop {
        if pending.is_empty() {
            match rx.recv() {
                Ok((title, x, y)) => {
                    pending.insert(
                        title,
                        Move {
                            x,
                            y,
                            until: Instant::now() + Duration::from_secs(2),
                        },
                    );
                }
                Err(_) => return,
            }
        }
        while let Ok((title, x, y)) = rx.try_recv() {
            pending.insert(
                title,
                Move {
                    x,
                    y,
                    until: Instant::now() + Duration::from_secs(2),
                },
            );
        }
        let now = Instant::now();
        let mut done = Vec::new();
        for (title, m) in &pending {
            let script = format!(
                "local t = {}; for _, w in ipairs(hl.get_windows()) do if w.title == t then hl.dispatch(hl.dsp.window.move({{ window = w, x = {}, y = {} }})); return true end end return false",
                lua_str(title),
                m.x,
                m.y
            );
            if let Some(out) = eval_lua(&script) {
                if out.trim() == "true" {
                    done.push(title.clone());
                    continue;
                }
            }
            if now >= m.until {
                done.push(title.clone());
            }
        }
        for t in done {
            pending.remove(&t);
        }
        if !pending.is_empty() {
            match rx.recv_timeout(Duration::from_millis(40)) {
                Ok((title, x, y)) => {
                    pending.insert(
                        title,
                        Move {
                            x,
                            y,
                            until: Instant::now() + Duration::from_secs(2),
                        },
                    );
                }
                Err(RecvTimeoutError::Timeout) => {}
                Err(RecvTimeoutError::Disconnected) => return,
            }
        }
    }
}

/// Переставить окно уведомления по физическим координатам.
/// В Hyprland 0.57 смещение окна на Wayland делается через Lua-диспатчер;
/// окно может появиться не сразу. Один фоновый поток хранит только последнюю
/// позицию для каждого заголовка, чтобы старые перестановки не перекрывали новые.
pub fn move_window(title: &str, x: i32, y: i32) {
    if !active() {
        return;
    }
    static TX: OnceLock<mpsc::Sender<(String, i32, i32)>> = OnceLock::new();
    let tx = TX.get_or_init(|| {
        let (tx, rx) = mpsc::channel();
        let _ = std::thread::Builder::new()
            .name("funpay-popup-move".into())
            .spawn(move || move_loop(rx));
        tx
    });
    let _ = tx.send((title.to_string(), x, y));
}
