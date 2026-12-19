#!/usr/bin/env bash
# Установщик Linux-порта FunPay Tools Desktop (неофициальный фанатский порт).
# Скачивает готовый бинарник из GitHub Releases, проверяет SHA256 и ставит
# приложение в ~/.local (бинарник, иконки, ярлык в лаунчере).
set -euo pipefail

REPO="haze22831/FunPay-Desktop"
APP_NAME="funpay-tools-desktop"
ASSET="funpay-tools-desktop-linux-x86_64.tar.gz"
PREFIX="${PREFIX:-$HOME/.local}"
VERSION="${FPT_VERSION:-}"

usage() {
    cat <<EOF
Usage: install.sh [OPTIONS]

Install FunPay Tools Desktop (unofficial Linux port) into ~/.local.

Options:
  -v, --version TAG   Install a specific release tag (e.g. v4.5.7-linux)
                      Default: latest release.
  --uninstall         Remove installed binary, desktop entry and icons.
                      User configuration in ~/.config/FunPayTools is kept.
  -h, --help          Show this help.

Environment:
  PREFIX            Install prefix (default: \$HOME/.local)
  FPT_VERSION       Same as --version
EOF
}

say() { printf '\033[1;34m==>\033[0m %s\n' "$*"; }
warn() { printf '\033[1;33mwarning:\033[0m %s\n' "$*" >&2; }
die() { printf '\033[1;31merror:\033[0m %s\n' "$*" >&2; exit 1; }

uninstall() {
    local share="${XDG_DATA_HOME:-$HOME/.local/share}"
    say "Removing $APP_NAME from $PREFIX"
    rm -f "$PREFIX/bin/$APP_NAME"
    rm -f "$share/applications/$APP_NAME.desktop"
    for size in 64 128 256; do
        rm -f "$share/icons/hicolor/${size}x${size}/apps/$APP_NAME.png"
    done
    rm -f "$HOME/.config/autostart/$APP_NAME.desktop"
    if command -v update-desktop-database >/dev/null 2>&1; then
        update-desktop-database "$share/applications" >/dev/null 2>&1 || true
    fi
    if command -v gtk-update-icon-cache >/dev/null 2>&1 && [ -d "$share/icons/hicolor" ]; then
        gtk-update-icon-cache -f -t "$share/icons/hicolor" >/dev/null 2>&1 || true
    fi
    say "Done. Configuration in ~/.config/FunPayTools was left untouched."
}

while [ $# -gt 0 ]; do
    case "$1" in
        -h|--help)
            usage
            exit 0
            ;;
        --uninstall)
            uninstall
            exit 0
            ;;
        -v|--version)
            [ $# -ge 2 ] || die "Option $1 requires a release tag"
            VERSION="$2"
            shift 2
            ;;
        *)
            die "Unknown option: $1 (use --help)"
            ;;
    esac
done

[ "$(uname -s)" = "Linux" ] || die "This installer supports Linux only."
[ "$(uname -m)" = "x86_64" ] || die "Unsupported architecture: $(uname -m) (x86_64 only)."

if [ -z "${XDG_DATA_HOME:-}" ]; then
    share="$HOME/.local/share"
else
    share="$XDG_DATA_HOME"
fi

if command -v curl >/dev/null 2>&1; then
    download() { curl -fsSL --retry 3 -o "$2" "$1"; }
elif command -v wget >/dev/null 2>&1; then
    download() { wget -q -O "$2" "$1"; }
else
    die "curl or wget is required."
fi

for tool in tar sha256sum; do
    command -v "$tool" >/dev/null 2>&1 || die "$tool is required."
done

if [ -n "$VERSION" ]; then
    BASE_URL="https://github.com/$REPO/releases/download/$VERSION"
    say "Installing release $VERSION"
else
    BASE_URL="https://github.com/$REPO/releases/latest/download"
    say "Installing the latest release"
fi

tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT

say "Downloading $ASSET"
download "$BASE_URL/$ASSET" "$tmp/$ASSET" || die "Failed to download $ASSET from $BASE_URL"
download "$BASE_URL/SHA256SUMS" "$tmp/SHA256SUMS" || die "Failed to download SHA256SUMS from $BASE_URL"

expected="$(awk -v f="$ASSET" '$2 == f || $2 == "*" f { print $1; exit }' "$tmp/SHA256SUMS")"
[ -n "$expected" ] || die "No checksum for $ASSET in SHA256SUMS"
printf '%s  %s\n' "$expected" "$tmp/$ASSET" | sha256sum -c - >/dev/null \
    || die "Checksum verification failed."

say "Extracting"
mkdir -p "$tmp/pkg"
tar -xzf "$tmp/$ASSET" -C "$tmp/pkg"
[ -f "$tmp/pkg/bin/$APP_NAME" ] || die "Archive does not contain bin/$APP_NAME"

# Предупредить о недостающих системных библиотеках (Arch Linux).
if command -v pacman >/dev/null 2>&1; then
    missing=""
    for pkg in gtk3 libappindicator-gtk3 libxkbcommon alsa-lib; do
        if ! pacman -Qq "$pkg" >/dev/null 2>&1; then
            missing="$missing $pkg"
        fi
    done
    if [ -n "$missing" ]; then
        warn "Missing packages:$missing"
        warn "Install them with: sudo pacman -S --needed$missing"
    fi
fi

bin_dir="$PREFIX/bin"
apps_dir="$share/applications"
icons_dir="$share/icons/hicolor"

mkdir -p "$bin_dir" "$apps_dir"
# Атомарная замена: не мешает, если старая версия ещё запущена.
install -Dm755 "$tmp/pkg/bin/$APP_NAME" "$bin_dir/.$APP_NAME.new"
mv -f "$bin_dir/.$APP_NAME.new" "$bin_dir/$APP_NAME"

for size in 64 128 256; do
    src="$tmp/pkg/share/icons/hicolor/${size}x${size}/apps/$APP_NAME.png"
    if [ -f "$src" ]; then
        install -Dm644 "$src" "$icons_dir/${size}x${size}/apps/$APP_NAME.png"
    fi
done

# Ярлык для лаунчера: Exec с абсолютным путём, т.к. ~/.local/bin может быть не в PATH.
desktop_src="$tmp/pkg/share/applications/$APP_NAME.desktop"
desktop_dst="$apps_dir/$APP_NAME.desktop"
if [ -f "$desktop_src" ]; then
    sed "s|^Exec=.*|Exec=\"$bin_dir/$APP_NAME\"|" "$desktop_src" > "$desktop_dst"
else
    cat > "$desktop_dst" <<EOF
[Desktop Entry]
Type=Application
Name=FunPay Tools
Comment=FunPay chat desktop client
Exec="$bin_dir/$APP_NAME"
Icon=$APP_NAME
Terminal=false
Categories=Network;Chat;InstantMessaging;
Keywords=FunPay;chat;messenger;
StartupNotify=true
StartupWMClass=$APP_NAME
EOF
fi
chmod 644 "$desktop_dst"

if command -v desktop-file-validate >/dev/null 2>&1; then
    desktop-file-validate "$desktop_dst" || warn "desktop-file-validate reported issues."
fi
if command -v update-desktop-database >/dev/null 2>&1; then
    update-desktop-database "$apps_dir" >/dev/null 2>&1 || true
fi
if command -v gtk-update-icon-cache >/dev/null 2>&1; then
    gtk-update-icon-cache -f -t "$icons_dir" >/dev/null 2>&1 || true
fi

say "Installed to $bin_dir/$APP_NAME"
say "Launcher entry: $desktop_dst"
if [ -n "$VERSION" ]; then
    say "Run 'funpay-tools-desktop' or open FunPay Tools from your app launcher."
else
    say "Run 'funpay-tools-desktop' or open FunPay Tools from your app launcher."
fi
