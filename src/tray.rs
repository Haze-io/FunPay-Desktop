//! Работа в фоне: значок в трее, автозапуск, один экземпляр программы.

/// Что попросили в трее.
pub enum Action {
    Show,
    Quit,
}

#[cfg(any(windows, target_os = "linux"))]
static LOGO: &[u8] = include_bytes!("../ui/icons/logo64.png");

#[cfg(windows)]
mod imp {
    use super::Action;
    use std::cell::RefCell;
    use tray_icon::menu::{Menu, MenuEvent, MenuId, MenuItem, PredefinedMenuItem};
    use tray_icon::{
        Icon, MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent,
    };

    struct Tray {
        _icon: TrayIcon,
        open: MenuId,
        quit: MenuId,
    }

    thread_local! {
        static T: RefCell<Option<Tray>> = const { RefCell::new(None) };
    }

    pub fn init() {
        let Ok(img) = image::load_from_memory(super::LOGO) else {
            return;
        };
        let img = img
            .resize(32, 32, image::imageops::FilterType::Lanczos3)
            .to_rgba8();
        let (w, h) = (img.width(), img.height());
        let Ok(icon) = Icon::from_rgba(img.into_raw(), w, h) else {
            return;
        };
        let menu = Menu::new();
        let open = MenuItem::new("Открыть FunPay Tools", true, None);
        let quit = MenuItem::new("Выход", true, None);
        let _ = menu.append_items(&[&open, &PredefinedMenuItem::separator(), &quit]);
        let built = TrayIconBuilder::new()
            .with_tooltip("FunPay Tools")
            .with_icon(icon)
            .with_menu(Box::new(menu))
            .with_menu_on_left_click(false)
            .build();
        match built {
            Ok(t) => T.with(|c| {
                *c.borrow_mut() = Some(Tray {
                    _icon: t,
                    open: open.id().clone(),
                    quit: quit.id().clone(),
                })
            }),
            Err(e) => crate::log::write(&format!("трей: {e}")),
        }
    }

    pub fn available() -> bool {
        T.with(|c| c.borrow().is_some())
    }

    pub fn poll() -> Option<Action> {
        let ids = T.with(|c| {
            c.borrow()
                .as_ref()
                .map(|t| (t.open.clone(), t.quit.clone()))
        })?;
        if let Ok(ev) = MenuEvent::receiver().try_recv() {
            if ev.id == ids.1 {
                return Some(Action::Quit);
            }
            if ev.id == ids.0 {
                return Some(Action::Show);
            }
        }
        while let Ok(ev) = TrayIconEvent::receiver().try_recv() {
            match ev {
                TrayIconEvent::Click {
                    button: MouseButton::Left,
                    button_state: MouseButtonState::Up,
                    ..
                } => return Some(Action::Show),
                TrayIconEvent::DoubleClick {
                    button: MouseButton::Left,
                    ..
                } => return Some(Action::Show),
                _ => {}
            }
        }
        None
    }

    pub fn remove() {
        T.with(|c| *c.borrow_mut() = None);
    }

    pub fn wait_ready(_max: std::time::Duration) {}

    /// Автозапуск Windows через HKCU\...\Run. В автозапуск пишем не тот exe, который запустили,
    /// а постоянную копию в папке программы (%APPDATA%\FunPayTools\app): ярлык и сам файл
    /// можно двигать куда угодно, автозапуск от этого не ломается.
    #[cfg(windows)]
    pub fn set_autostart(on: bool) {
        use winreg::enums::*;
        use winreg::RegKey;
        let Ok((key, _)) = RegKey::predef(HKEY_CURRENT_USER)
            .create_subkey("Software\\Microsoft\\Windows\\CurrentVersion\\Run")
        else {
            return;
        };
        if on {
            let target = super::stable_copy().or_else(|| std::env::current_exe().ok());
            if let Some(exe) = target {
                let _ = key.set_value(
                    "FunPayTools",
                    &format!("\"{}\" --background", exe.display()),
                );
            }
        } else {
            let _ = key.delete_value("FunPayTools");
        }
    }

}

/// На Linux tray-icon работает через GTK: значок создаётся и обслуживается
/// в отдельном потоке с собственным GTK main loop, а главный поток забирает
/// события меню/иконки в `poll()`.
#[cfg(target_os = "linux")]
mod imp {
    use super::Action;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::{Mutex, OnceLock};
    use tray_icon::menu::{Menu, MenuEvent, MenuId, MenuItem, PredefinedMenuItem};
    use tray_icon::{
        Icon, MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent,
    };

    static OK: AtomicBool = AtomicBool::new(false);
    static IDS: OnceLock<Mutex<Option<(MenuId, MenuId)>>> = OnceLock::new();

    pub fn init() {
        let _ = std::thread::Builder::new()
            .name("funpay-tray".into())
            .spawn(|| {
                if gtk::init().is_err() {
                    crate::log::write("трей: не удалось запустить GTK");
                    return;
                }
                let Ok(img) = image::load_from_memory(super::LOGO) else {
                    return;
                };
                let img = img
                    .resize(32, 32, image::imageops::FilterType::Lanczos3)
                    .to_rgba8();
                let (w, h) = (img.width(), img.height());
                let Ok(icon) = Icon::from_rgba(img.into_raw(), w, h) else {
                    return;
                };
                let menu = Menu::new();
                let open = MenuItem::new("Открыть FunPay Tools", true, None);
                let quit = MenuItem::new("Выход", true, None);
                let _ = menu.append_items(&[&open, &PredefinedMenuItem::separator(), &quit]);
                let built = TrayIconBuilder::new()
                    .with_tooltip("FunPay Tools")
                    .with_icon(icon)
                    .with_menu(Box::new(menu))
                    .with_menu_on_left_click(false)
                    .build();
                match built {
                    Ok(tray) => {
                        let ids = (open.id().clone(), quit.id().clone());
                        if let Ok(mut slot) = IDS.get_or_init(|| Mutex::new(None)).lock() {
                            *slot = Some(ids);
                        }
                        OK.store(true, Ordering::Relaxed);
                        // Держим иконку и меню живыми, пока крутится GTK event loop.
                        let _tray = tray;
                        gtk::main();
                        OK.store(false, Ordering::Relaxed);
                    }
                    Err(e) => crate::log::write(&format!("трей: {e}")),
                }
            });
    }

    pub fn available() -> bool {
        OK.load(Ordering::Relaxed)
    }

    pub fn poll() -> Option<Action> {
        let ids = IDS
            .get()
            .and_then(|m| m.lock().ok())
            .and_then(|g| g.clone())?;
        if let Ok(ev) = MenuEvent::receiver().try_recv() {
            if ev.id == ids.1 {
                return Some(Action::Quit);
            }
            if ev.id == ids.0 {
                return Some(Action::Show);
            }
        }
        while let Ok(ev) = TrayIconEvent::receiver().try_recv() {
            match ev {
                TrayIconEvent::Click {
                    button: MouseButton::Left,
                    button_state: MouseButtonState::Up,
                    ..
                } => return Some(Action::Show),
                TrayIconEvent::DoubleClick {
                    button: MouseButton::Left,
                    ..
                } => return Some(Action::Show),
                _ => {}
            }
        }
        None
    }

    pub fn remove() {
        OK.store(false, Ordering::Relaxed);
    }

    /// Linux-трей создаётся в отдельном потоке с GTK: дождаться готовности,
    /// чтобы запуск с `--background` не показал окно раньше времени.
    pub fn wait_ready(max: std::time::Duration) {
        let until = std::time::Instant::now() + max;
        while std::time::Instant::now() < until {
            if available() {
                return;
            }
            std::thread::sleep(std::time::Duration::from_millis(15));
        }
    }

    pub fn set_autostart(on: bool) {
        super::linux_autostart(on);
    }
}

#[cfg(not(any(windows, target_os = "linux")))]
mod imp {
    use super::Action;
    pub fn init() {}
    pub fn available() -> bool {
        false
    }
    pub fn poll() -> Option<Action> {
        None
    }
    pub fn remove() {}
    pub fn wait_ready(_max: std::time::Duration) {}
    pub fn set_autostart(_on: bool) {}
}

pub use imp::*;

#[cfg(target_os = "linux")]
fn linux_autostart(on: bool) {
    let Some(base) = directories::BaseDirs::new() else {
        return;
    };
    let dir = base.config_dir().join("autostart");
    let path = dir.join("funpay-tools.desktop");
    if !on {
        let _ = std::fs::remove_file(path);
        return;
    }

    let Ok(exe) = std::env::current_exe() else {
        return;
    };
    let command = desktop_exec_path(&exe);
    let content = format!(
        "[Desktop Entry]\nType=Application\nName=FunPay Tools\nComment=FunPay chat desktop client\nExec={command} --background\nTerminal=false\nX-GNOME-Autostart-enabled=true\n"
    );
    if let Err(e) = std::fs::create_dir_all(&dir).and_then(|()| std::fs::write(&path, content)) {
        crate::log::write(&format!("не удалось настроить автозапуск: {e}"));
    }
}

#[cfg(target_os = "linux")]
fn desktop_exec_path(path: &std::path::Path) -> String {
    let raw = path.to_string_lossy();
    let escaped = raw
        .replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('$', "\\$")
        .replace('`', "\\`")
        .replace('%', "%%");
    format!("\"{escaped}\"")
}

// ------------------------------------------------------------ постоянная копия для автозапуска

#[cfg(windows)]
fn stable_dir() -> std::path::PathBuf {
    crate::config::dir().join("app")
}

#[cfg(windows)]
pub fn stable_path() -> std::path::PathBuf {
    stable_dir().join("FunPayTools.exe")
}

#[cfg(windows)]
fn same_file(a: &std::path::Path, b: &std::path::Path) -> bool {
    match (a.canonicalize(), b.canonicalize()) {
        (Ok(x), Ok(y)) => x == y,
        _ => false,
    }
}

/// Отметка сборки: версия и размер файла. По ней видно, что в папке программы лежит другая сборка.
#[cfg(windows)]
fn build_mark(path: &std::path::Path) -> String {
    let size = std::fs::metadata(path).map(|m| m.len()).unwrap_or(0);
    format!("{} {size}", env!("CARGO_PKG_VERSION"))
}

/// Держит в папке программы копию того exe, который сейчас запущен, для автозапуска.
/// Запущенный файл всегда главный: какую сборку человек открыл, та и попадёт в автозапуск.
#[cfg(windows)]
pub fn stable_copy() -> Option<std::path::PathBuf> {
    let cur = std::env::current_exe().ok()?;
    let dst = stable_path();
    let mark_file = stable_dir().join("version.txt");
    let mark = build_mark(&cur);
    if same_file(&cur, &dst) {
        let _ = std::fs::write(&mark_file, &mark);
        return Some(dst);
    }
    let have = std::fs::read_to_string(&mark_file).unwrap_or_default();
    let dst_size = std::fs::metadata(&dst).map(|m| m.len()).ok();
    let cur_size = std::fs::metadata(&cur).map(|m| m.len()).ok();
    let need = !dst.exists() || have.trim() != mark || dst_size != cur_size;
    if need {
        let _ = std::fs::create_dir_all(stable_dir());
        let tmp = dst.with_extension("exe.new");
        if std::fs::copy(&cur, &tmp).is_ok() {
            let _ = std::fs::remove_file(dst.with_extension("exe.old"));
            // запущенную копию заменить нельзя, но можно переименовать
            if dst.exists() && std::fs::remove_file(&dst).is_err() {
                let _ = std::fs::rename(&dst, dst.with_extension("exe.old"));
            }
            if std::fs::rename(&tmp, &dst).is_err() {
                let _ = std::fs::remove_file(&tmp);
                return dst.exists().then_some(dst);
            }
            let _ = std::fs::write(&mark_file, &mark);
        }
    }
    dst.exists().then_some(dst)
}

// ------------------------------------------------------------ один экземпляр

const PORT: u16 = 48217;

/// Если программа уже запущена, просим её показать окно и возвращаем true.
pub fn signal_running() -> bool {
    use std::io::Write;
    match std::net::TcpStream::connect_timeout(
        &std::net::SocketAddr::from(([127, 0, 0, 1], PORT)),
        std::time::Duration::from_millis(300),
    ) {
        Ok(mut s) => {
            let _ = s.write_all(b"show");
            true
        }
        Err(_) => false,
    }
}

/// Слушаем второй запуск: он присылает «show», показываем окно.
pub fn listen(on_show: impl Fn() + Send + 'static) {
    let Ok(l) = std::net::TcpListener::bind(("127.0.0.1", PORT)) else {
        return;
    };
    std::thread::spawn(move || {
        use std::io::Read;
        for mut c in l.incoming().flatten() {
            let mut buf = [0u8; 8];
            let n = c.read(&mut buf).unwrap_or(0);
            if &buf[..n] == b"show" {
                on_show();
            }
        }
    });
}

/// После обновления: ждём, пока старая копия программы закроется и освободит порт.
pub fn wait_free(secs: u64) {
    let until = std::time::Instant::now() + std::time::Duration::from_secs(secs);
    while std::time::Instant::now() < until {
        if std::net::TcpListener::bind(("127.0.0.1", PORT)).is_ok() {
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(250));
    }
}
