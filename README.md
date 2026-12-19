> [!IMPORTANT]
> **Это неофициальный фанатский Linux-порт, а не официальный проект.**
> Оригинальный автор и разработчик — **[XaviersDev](https://github.com/XaviersDev)** ([оригинальный репозиторий FunPay-Desktop](https://github.com/XaviersDev/FunPay-Desktop)); все права на оригинал принадлежат ему.
> Порт развивается в ветке `linux-port` и **тестировался только на Arch Linux + Hyprland**. На других дистрибутивах и окружениях работоспособность не гарантируется.
> Встроенный браузер и автообновление на Linux отключены — подробности ниже.

## 🚀 Установка (Linux)

Поддерживается **Arch Linux** (и Arch-based дистрибутивы). Нужны `gtk3`, `libappindicator-gtk3`, `libxkbcommon`, `alsa-lib` (и `curl`).

Установка одной командой:

```bash
curl -fsSL https://raw.githubusercontent.com/haze22831/FunPay-Desktop/linux-port/install.sh | bash
```

Если каких-то зависимостей не хватает, установщик подскажет; заранее поставить их можно так:

```bash
sudo pacman -S --needed gtk3 libappindicator-gtk3 libxkbcommon alsa-lib
```

Установщик скачивает готовый бинарник из [GitHub Releases](../../releases), проверяет SHA256 и ставит:

*   бинарник — `~/.local/bin/funpay-tools-desktop`;
*   иконки — `~/.local/share/icons/hicolor/{64,128,256}x{...}/apps/`;
*   ярлык в лаунчере — `~/.local/share/applications/funpay-tools-desktop.desktop`.

После установки запустите **FunPay Tools** из меню приложений или командой:

```bash
~/.local/bin/funpay-tools-desktop
```

Полезные опции установщика:

```bash
# обновление — просто запустите установщик ещё раз
curl -fsSL https://raw.githubusercontent.com/haze22831/FunPay-Desktop/linux-port/install.sh | bash

# конкретная версия
curl -fsSL https://raw.githubusercontent.com/haze22831/FunPay-Desktop/linux-port/install.sh | bash -s -- --version v4.5.7-linux

# удаление (настройки в ~/.config/FunPayTools сохраняются)
curl -fsSL https://raw.githubusercontent.com/haze22831/FunPay-Desktop/linux-port/install.sh | bash -s -- --uninstall
```

> [!NOTE]
> Не хотите запускать скрипт через `curl | bash`? Скачайте его и посмотрите перед запуском:
> `curl -fsSL https://raw.githubusercontent.com/haze22831/FunPay-Desktop/linux-port/install.sh -o install.sh && less install.sh && bash install.sh`.

### 🛠 Сборка из исходников

```bash
# Arch Linux: системные зависимости
sudo pacman -S --needed base-devel rust gtk3 libappindicator-gtk3 libxkbcommon alsa-lib

git clone -b linux-port https://github.com/haze22831/FunPay-Desktop.git
cd FunPay-Desktop
cargo build --release --locked
./target/release/funpay-tools-desktop
```

### 🐧 Особенности Linux-версии

*   **Настройки и сессия** хранятся в `~/.config/FunPayTools/desktop.json`.
*   **Трей** работает через `libappindicator` (нужен StatusNotifier/SNI в панели). Закрытие окна прячет его в трей, сообщения продолжают приходить.
*   **Автозапуск** пишется в `~/.config/autostart/funpay-tools.desktop`. Hyprland сам по себе XDG Autostart не читает — добавьте `exec-once = ~/.local/bin/funpay-tools-desktop --background` в конфиг Hyprland или используйте uwsm.
*   **Hyprland**: собственные всплывающие уведомления позиционируются в углу с учётом `reserved`-областей панелей/дока, складываются в стек и не перехватывают фокус.
*   **Тема**: светлая/тёмная/как в системе; системная тема на Linux определяется через `gsettings get org.gnome.desktop.interface color-scheme` (с фолбэком на `GTK_THEME`).
*   **Вход** — по Golden Key: встроенный браузер WebView2 доступен только в Windows, ссылки FunPay открываются во внешнем браузере.
*   **Автообновление** и интеграция с рабочим столом/обоями Windows отключены. Для обновления запустите установщик ещё раз.
*   **Уведомления** — через `notify-rust` (или собственные окна), **звук** — через `rodio`, **статус Discord** — через Unix-сокет.

---

<p align="center"><img src="read_assets/plaque_features.jpg" width="100%" /></p>

### 💬 Чаты и переписка

*   **Папки**: все чаты, личные, непрочитанные, общие, архив и свои папки. Поиск по чатам
*   **Правый клик по чату**: закрепить, прочитано, без звука, в папку, в архив, открыть на FunPay
*   **Общий чат FunPay**, игровые чаты и общий чат пользователей FunPay Tools
*   **Видно, кто из собеседников тоже пользуется FunPay Tools**
*   **Ответы с цитатой**, закреплённое сообщение, выделение и копирование текста, `Ctrl+A/C/X/V` везде
*   **Кликабельные ссылки** и кнопка "Открыть заказ" под оповещениями FunPay
*   **Альбомы фото**, просмотр на весь экран, отправка с подписью через скрепку или `Ctrl+V`, стикеры

### ⚡ Шаблоны и ИИ

*   **Кнопки-шаблоны** над полем, под полем, полосой сверху или снизу, или меню у стикеров
*   **Свой вид**: форма, размер, заливка, выравнивание, цвет и картинка у каждой кнопки
*   **Переменные** `$username`, `$welcome`, `$lot_name`, `$order_id`, `$order_link`, `{buyername}` и другие
*   **Бинды** `Alt + цифра` и поиск шаблона через `/` в начале сообщения
*   **Переписать с ИИ**: правый клик по кнопке отправки превращает черновик в вежливый ответ с учётом переписки

### 📦 Сделки и финансы

*   **Продажи и покупки** с фильтром: оплачен, закрыт, возврат
*   **Экран заказа**: возврат, подтверждение, свой отзыв, ответ на отзыв с правкой и удалением
*   **Финансы**: операции, баланс и сумма "В заморозке"
*   **Лоты**: можно редактировать свои лоты и смотреть

### 👤 Профили и аккаунты

*   **Профиль любого пользователя**: лоты, отзывы, рейтинг, описание и баннер
*   **Своё описание** правится прямо в программе
*   **Цветные ники донатеров** с градиентом и анимацией
*   **Несколько аккаунтов** с быстрым переключением

### 🔔 Уведомления и фон

*   **Свои окна уведомлений** в любом углу экрана: сколько сразу, имя, текст, значок — или системные уведомления
*   **Звук** работает отдельно от всплывающих окон
*   **Трей и автозапуск**: крестик прячет окно, сообщения продолжают приходить

### 🎨 Интерфейс

*   **Светлая, тёмная или как в системе**, импорт своих тем `.tdesktop-theme` и `.attheme`
*   **Встроенный браузер** со вкладками для страниц FunPay *(только Windows; на Linux — Golden Key и внешний браузер)*
*   **Готовые темы** из расширения FunPay Tools
*   **Мгновенный запуск**: чаты сохраняются на компьютере и видны сразу
*   **Автообновление** с GitHub *(только Windows; на Linux — повторный запуск установщика)*

<p align="center">
  <img src="read_assets/screens/1_chats.jpg" width="100%" />
</p>

---

> [!WARNING]
> Программа работает напрямую с сайтом FunPay через ваш вход. Golden Key и куки хранятся **только** на вашем компьютере в `~/.config/FunPayTools/desktop.json` и никуда не передаются.

---

<p align="center"><img src="read_assets/plaque_security.jpg" width="100%" /></p>

*   🔐 Golden Key и куки лежат только в `~/.config/FunPayTools/desktop.json` на вашем компьютере
*   🧾 Журнал ошибок в настройках не содержит ключей и паролей, они вырезаются
*   🔄 Релизы Linux-порта собираются из исходников этого репозитория в GitHub Actions, контрольная сумма файла проверяется установщиком

---

<p align="center"><img src="read_assets/plaque_support.jpg" width="100%" /></p>

<div align="center">

  <a href="https://t.me/fptools"><img src="https://img.shields.io/badge/%D0%9F%D0%BE%D0%B4%D0%B4%D0%B5%D1%80%D0%B6%D0%BA%D0%B0-Telegram-3A7FD5?style=for-the-badge&logo=telegram&logoColor=white&color=3A7FD5&labelColor=1E2C40" alt=""/></a>
  <a href="https://discord.gg/c8A9v58CQw"><img src="https://img.shields.io/badge/%D0%A1%D0%BE%D0%BE%D0%B1%D1%89%D0%B5%D1%81%D1%82%D0%B2%D0%BE-Discord-3A7FD5?style=for-the-badge&logo=discord&logoColor=white&color=3A7FD5&labelColor=1E2C40" alt=""/></a>
  <a href="../../stargazers"><img src="https://img.shields.io/badge/%D0%9F%D0%BE%D1%81%D1%82%D0%B0%D0%B2%D0%B8%D1%82%D1%8C_%E2%AD%90-Star-3A7FD5?style=for-the-badge&logo=github&logoColor=white&color=3A7FD5&labelColor=1E2C40" alt=""/></a>
  <a href="../../issues"><img src="https://img.shields.io/badge/%D0%A1%D0%BE%D0%BE%D0%B1%D1%89%D0%B8%D1%82%D1%8C-%D0%BE_%D0%B1%D0%B0%D0%B3%D0%B5-3A7FD5?style=for-the-badge&logo=github&logoColor=white&color=3A7FD5&labelColor=1E2C40" alt=""/></a>

</div>

<br>

Оригинальная **Windows-версия** (`.exe`, встроенный браузер, автообновление) доступна в репозитории автора: [XaviersDev/FunPay-Desktop](https://github.com/XaviersDev/FunPay-Desktop).

Нашли баг Linux-порта или есть идея? Создайте [**Issue**](../../issues).

---

### ⚖️ Отказ от ответственности
*Программа не является официальным клиентом FunPay. Оригинальный проект — FunPay Tools Desktop от [XaviersDev](https://github.com/XaviersDev); этот Linux-порт — неофициальный фанатский, сделан [haze22831](https://github.com/haze22831) и не связан с FunPay. Используйте на свой страх и риск.*

<div align="center">

  [![Footer](https://capsule-render.vercel.app/api?type=waving&color=0:5B9BEA,100:3A7FD5&height=82&section=footer)](https://github.com/XaviersDev/FunPay-Desktop)

</div>
