# FunPay Tools Desktop — Linux port

Состояние порта на ветке `linux-port`. Файл для передачи контекста между сессиями.

## Статус

- `cargo check` на Linux (Arch): **проходит без ошибок** (15 pre-existing предупреждений).
- `cargo test` на Linux (Arch): **53 passed, 0 failed, 6 ignored**.
- Проверено вживую на Arch Linux + Hyprland 0.57.2 (Caelestia/quickshell): запуск, тёмная тема, трей (SNI зарегистрирован), всплывающие уведомления в правом нижнем углу с учётом reserved-областей панели, без перехвата фокуса.
- Исправлен устаревший тест `update::tests::versions` (проверял `v4.5.3 > current()` при версии 4.5.7).
- Windows-код не удалён: платформенные части обёрнуты в `#[cfg(windows)]` или имеют non-Windows реализацию/заглушку.
- По договорённости пропущены: встроенный браузер и автообновление на Linux.
- Установка одной командой: `install.sh` (скачивает релиз, проверяет SHA256, ставит в `~/.local`, поддерживает `--version` и `--uninstall`); релизы собираются GitHub Actions в контейнере `archlinux:base-devel` (`.github/workflows/release-linux.yml`); README переписан под Linux.

## Что сделано

- `Cargo.toml`: `rodio` доступен на всех ОС; `tray-icon` подключён для Windows и Linux (`target_os = "linux"`), опциональная фича `linux-tray` убрана — трей на Linux собирается всегда.
- `build.rs`: ресурсы Windows подключаются только при `CARGO_CFG_TARGET_OS == windows`.
- `main.rs`: Windows-атрибуты окна (`skip_taskbar`, `undecorated_shadow`) под `cfg(windows)`; свойства Slint `St.linux_platform`, `St.upd_supported`; на Linux автообновление отключено; `tray_ok` = Windows или Linux; `slint::set_xdg_app_id("funpay-tools-desktop")` для Wayland/X11 (сопоставление с `.desktop`, иконка в панели задач); при старте добавляется Hyprland-правило для окон уведомлений.
- `hypr.rs` (Linux): интеграция с Hyprland через `hyprctl` — правило для окон уведомлений (`float`, `no_focus`, `no_initial_focus`, `no_anim`), позиционирование уведомлений через Lua-диспатчер `hl.dsp.window.move` (один фоновый поток хранит последнюю позицию для каждого заголовка, чтобы старые перестановки не перекрывали новые), чтение `reserved` монитора из `hyprctl -j monitors`.
- `tray.rs`: реальный трей для Windows/Linux; на Linux `tray-icon` создаётся и обслуживается в отдельном потоке с GTK main loop (`gtk = "0.18"`), главный поток забирает события в `poll()`; запуск с `--background` ждёт готовности трея (`wait_ready`, до 2 с), чтобы не показать окно; Linux-автозапуск через XDG Autostart с `--background`; Windows-копия exe и реестр под `cfg(windows)`; заглушка для остальных ОС.
- `sys.rs`: Windows-уведомления/реестр/AUMID/иконка под `cfg(windows)`; на Linux уведомления через `notify-rust`; звук `rodio`; `os_dark()` на Linux читает `gsettings get org.gnome.desktop.interface color-scheme` (кэш 5 с) с фолбэком на `GTK_THEME`; ссылки через `open`.
- `browser.rs`: WebView2 только Windows; на Linux встроенный вход отключён (сообщение про Golden Key), вкладки открываются во внешнем браузере.
- `popup.rs` / `widgets.rs` / `wallpaper.rs`: WinAPI и встраивание в рабочий стол/обои под `cfg(windows)`; на Linux попапы используют монитор через winit, а в Hyprland вычитают `reserved` (панели/док) и позиционируются через `hypr.rs`; заголовок окна уведомления уникальный (`FunPay Tools Notification N`); старые виджеты отключены (`WIDGETS_ENABLED = false` в `feat5.rs`).
- `discord.rs`: Unix-сокет `/tmp/discord-ipc-*` (или `XDG_RUNTIME_DIR`).
- Slint: `ui/globals.slint` (`linux-platform`, `upd-supported`), тексты входа/настроек/обновлений в `ui/screens.slint`; в `ui/templates.slint` устаревший `viewport-y` заменён на `content-y`; `ui/notify.slint` получил `win-title`.
- README: добавлена секция сборки и ограничений на Linux.
- Убраны платформенные dead-code предупреждения (`AUMID`, `ARROWS_PNG`, `stable_dir`, `wallpaper::changed/crop`, `put_wall`, неиспользуемый `scale`).

## Известные ограничения / что осталось

1. Встроенный браузер на Linux не реализован: вход только по Golden Key, ссылки — во внешнем браузере (по договорённости пропущено).
2. Автообновление на Linux отключено (по договорённости пропущено); обновление — пересборкой/переустановкой бинарника.
3. Виджеты на рабочем столе отключены глобально (`WIDGETS_ENABLED = false`); `widgets::work_area()` для не-Windows возвращает заглушку `1920×1080`, `wallpaper` только Windows.
4. Позиционирование окон уведомлений реализовано для Hyprland (через `hyprctl`); под другими Wayland-композиторами окно останется по центру (клиент не может задать позицию на Wayland без layer-shell).
5. Автозапуск пишется в XDG Autostart (`~/.config/autostart/funpay-tools.desktop`); Hyprland сам по себе XDG Autostart не читает — нужен `exec-once`/uwsm или другой runner.
6. Оставшиеся предупреждения компиляции (15 шт.) — pre-existing dead code (`update::Release::notes`, `worker::Open::peer_id`, `ui::tab_title/tab_state` и др.); к платформенному порту не относятся.
7. Не проверена кросс-компиляция под Windows после правок (локально нет Windows target); Windows-код сохранялся без изменений логики.

## Проверка

```bash
cargo check 2>&1 | tail -40
cargo test 2>&1 | tail -40
# запуск (нужен рабочий Wayland/X11 и системные библиотеки):
cargo build --release
```

## Правила для следующих сессий

- Не удалять Windows-код, оборачивать в `#[cfg(windows)]`.
- Не рефакторить чужой код без необходимости.
- Вывод `cargo` всегда обрезать через `| tail -40`.
- Завершая этап, делать коммит и обновлять `PORTING.md`.
