#!/usr/bin/env bash
set -euo pipefail

REPOSITORY=${ONCA_REPOSITORY:-SilverJagHQ/onca}
API_URL=${ONCA_API_URL:-https://api.github.com}
DOWNLOAD_URL=${ONCA_DOWNLOAD_URL:-https://github.com}
DESKTOP_FILE_NAME=org.quadrahq.Quadra.desktop

BIN_HOME=${XDG_BIN_HOME:-$HOME/.local/bin}
DATA_HOME=${XDG_DATA_HOME:-$HOME/.local/share}
CONFIG_HOME=${XDG_CONFIG_HOME:-$HOME/.config}
CACHE_HOME=${XDG_CACHE_HOME:-$HOME/.cache}

QUADRA_BIN=$BIN_HOME/quadra
ONCA_SYMLINK=$BIN_HOME/onca
WEB_WINDOW_BIN=$BIN_HOME/quadra-web-window
ENGINE_DIR=$DATA_HOME/onca/engine
ICON_THEME_DIR=$DATA_HOME/icons/hicolor
QUADRA_ICON_DIR=$DATA_HOME/quadra/icons
APPLICATIONS_DIR=$DATA_HOME/applications

action=install
purge=0
tag=
temporary_files=()

usage() {
    cat <<'USAGE'
Onca userspace installer (no root required)

  curl -fsSL https://raw.githubusercontent.com/SilverJagHQ/onca/main/install.sh | bash
  curl -fsSL https://raw.githubusercontent.com/SilverJagHQ/onca/main/install.sh | bash -s -- [options]

Downloads the latest verified Onca release tarball from SilverJagHQ/onca,
checks SHA256SUMS before extracting, installs quadra, quadra-web-window, and
onca-engine under ~/.local, installs the desktop entry and hicolor icons, and
refreshes desktop caches.

Options:
  --version TAG    install a specific release tag (for example v0.1.0)
  --uninstall      remove installed Onca binaries, engine, and desktop entry
  --purge          with --uninstall, also delete Onca/Quadra config and data
  -h, --help       show this help
USAGE
}

say() { printf '  %s\n' "$*"; }
fail() { printf 'error: %s\n' "$*" >&2; exit 1; }

cleanup() {
    local item
    for item in "${temporary_files[@]+"${temporary_files[@]}"}"; do
        rm -rf -- "$item"
    done
}

need() {
    command -v "$1" >/dev/null 2>&1 || fail "$1 is required. $2"
}

make_temp_dir() {
    local dir
    dir=$(mktemp -d) || fail "could not create temporary directory"
    temporary_files+=("$dir")
    printf '%s\n' "$dir"
}

check_machine() {
    ARCH=$(uname -m)
    case $ARCH in
        x86_64) ;;
        *) fail "Prebuilt Onca releases currently target x86_64 Linux (detected $ARCH). Build from source instead." ;;
    esac
    need curl "Install curl with your package manager and run this again."
    need tar "Install tar with your package manager and run this again."
    need sha256sum "Install coreutils and run this again."
}

latest_tag() {
    local response found
    response=$(curl -fsSL -H 'Accept: application/vnd.github+json' \
        "$API_URL/repos/$REPOSITORY/releases/latest" 2>/dev/null) || \
    response=$(curl -fsSL -H 'Accept: application/vnd.github+json' \
        "$API_URL/repos/$REPOSITORY/releases?per_page=10") || \
        fail "could not query GitHub releases for $REPOSITORY."
    found=$(printf '%s\n' "$response" \
        | grep -o '"tag_name"[[:space:]]*:[[:space:]]*"[^"]*"' | head -n 1 \
        | sed 's/.*:[[:space:]]*"\(.*\)"/\1/')
    [ -n "$found" ] || fail "no published release found for $REPOSITORY yet."
    printf '%s\n' "$found"
}

check_tag() {
    printf '%s\n' "$1" | grep -Eq '^v[0-9]+\.[0-9]+\.[0-9]+([-+][0-9A-Za-z.-]+)?$' \
        || fail "'$1' is not a valid release tag (expected e.g. v0.1.0)."
}

release_url() {
    printf '%s/%s/releases/download/%s' "$DOWNLOAD_URL" "$REPOSITORY" "$tag"
}

download_verified() {
    local name=$1 destination=$2 checksums expected actual
    checksums=$(curl -fsSL "$(release_url)/SHA256SUMS") \
        || fail "release $tag has no SHA256SUMS; refusing to install unverified files."
    expected=$(printf '%s\n' "$checksums" | awk -v name="$name" \
        '{ file = $2; sub(/^\*/, "", file) } file == name { print $1; exit }')
    [ -n "$expected" ] || fail "SHA256SUMS for $tag does not contain $name."

    curl -fL --progress-bar -o "$destination" "$(release_url)/$name" \
        || fail "failed to download $name."
    actual=$(sha256sum "$destination" | awk '{ print $1 }')
    [ "$actual" = "$expected" ] \
        || fail "SHA-256 mismatch for $name (expected $expected, got $actual). Aborting."
    say "Verified SHA-256 for $name"
}

quote_for_exec() {
    printf '"%s"' "$(printf '%s' "$1" | sed 's/\\/\\\\/g; s/"/\\"/g; s/`/\\`/g; s/\$/\\$/g')"
}

refresh_caches() {
    if command -v gtk-update-icon-cache >/dev/null 2>&1; then
        gtk-update-icon-cache -f -t "$ICON_THEME_DIR" >/dev/null 2>&1 || true
    fi
    if command -v gtk4-update-icon-cache >/dev/null 2>&1; then
        gtk4-update-icon-cache -f -t "$ICON_THEME_DIR" >/dev/null 2>&1 || true
    fi
    if command -v update-desktop-database >/dev/null 2>&1; then
        update-desktop-database "$APPLICATIONS_DIR" >/dev/null 2>&1 || true
    fi
    if command -v kbuildsycoca6 >/dev/null 2>&1; then
        kbuildsycoca6 --noincremental >/dev/null 2>&1 || true
    fi
}

install_release() {
    local work archive unpacked missing
    work=$(make_temp_dir)
    archive="$work/Onca-$tag-$ARCH.tar.gz"

    say "Downloading Onca $tag ($ARCH) from $REPOSITORY..."
    download_verified "Onca-$tag-$ARCH.tar.gz" "$archive"

    tar -xzf "$archive" -C "$work" || fail "failed to extract Onca-$tag-$ARCH.tar.gz."
    unpacked="$work/Onca-$ARCH"
    [ -f "$unpacked/bin/quadra" ] || fail "archive is missing bin/quadra."
    [ -f "$unpacked/bin/quadra-web-window" ] || fail "archive is missing bin/quadra-web-window."
    [ -f "$unpacked/onca-engine/bin/rosemary" ] || fail "archive is missing onca-engine/bin/rosemary."

    mkdir -p "$BIN_HOME" "$ENGINE_DIR/bin" "$ENGINE_DIR/lib" \
        "$ICON_THEME_DIR" "$QUADRA_ICON_DIR" "$APPLICATIONS_DIR" "$DATA_HOME/onca"

    install -m 755 -- "$unpacked/bin/quadra" "$QUADRA_BIN"
    ln -sf -- "$QUADRA_BIN" "$ONCA_SYMLINK"
    install -m 755 -- "$unpacked/bin/quadra-web-window" "$WEB_WINDOW_BIN"

    install -m 755 -- "$unpacked/onca-engine/bin/rosemary" "$ENGINE_DIR/bin/rosemary"
    if [ -f "$unpacked/onca-engine/lib/libSDL3.so.0" ]; then
        install -m 755 -- "$unpacked/onca-engine/lib/libSDL3.so.0" "$ENGINE_DIR/lib/libSDL3.so.0"
    fi
    for license in LICENSE LICENSE.SDL3; do
        if [ -f "$unpacked/onca-engine/$license" ]; then
            install -m 644 -- "$unpacked/onca-engine/$license" "$ENGINE_DIR/$license"
        fi
    done

    if [ -d "$unpacked/share/icons/hicolor" ]; then
        cp -a "$unpacked/share/icons/hicolor/." "$ICON_THEME_DIR/"
    fi
    if [ -f "$unpacked/share/icons/onca.svg" ]; then
        install -m 644 -- "$unpacked/share/icons/onca.svg" "$DATA_HOME/onca/onca.svg"
    fi
    if [ -f "$unpacked/share/icons/hicolor/256x256/apps/org.quadrahq.Quadra.png" ]; then
        install -m 644 -- "$unpacked/share/icons/hicolor/256x256/apps/org.quadrahq.Quadra.png" \
            "$QUADRA_ICON_DIR/org.quadrahq.Quadra.png"
    fi

    cat > "$APPLICATIONS_DIR/$DESKTOP_FILE_NAME" <<ENTRY
[Desktop Entry]
Type=Application
Name=Onca
Comment=Run Roblox on Linux with Onca RTX Ultra
Exec=$(quote_for_exec "$QUADRA_BIN")
Icon=org.quadrahq.Quadra
Keywords=onca;roblox;game;gaming;social;experience;launcher;
Categories=GNOME;GTK;Game;
Terminal=false
StartupNotify=true
StartupWMClass=org.quadrahq.Quadra
ENTRY

    refresh_caches

    say "Installed launcher:    $QUADRA_BIN (and $ONCA_SYMLINK)"
    say "Installed web helper:  $WEB_WINDOW_BIN"
    say "Installed onca-engine: $ENGINE_DIR/bin/rosemary"
    say "Installed desktop app: $APPLICATIONS_DIR/$DESKTOP_FILE_NAME"

    if command -v ldd >/dev/null 2>&1; then
        missing=$(ldd "$QUADRA_BIN" "$WEB_WINDOW_BIN" 2>/dev/null | awk '/not found/ { print $1 }' | sort -u)
        if [ -n "$missing" ]; then
            say "Runtime libraries missing on this host:"
            printf '%s\n' "$missing" | sed 's/^/    - /'
            say "Install GTK 4.18+, Libadwaita 1.9+, and WebKitGTK 6.0 via your package manager."
        fi
    fi

    case ":$PATH:" in
        *":$BIN_HOME:"*) ;;
        *) say "Tip: add $BIN_HOME to your PATH to launch with 'onca' or 'quadra'." ;;
    esac
    say "Done. Launch Onca from your app menu or run 'onca'."
}

uninstall() {
    rm -f -- "$QUADRA_BIN" "$ONCA_SYMLINK" "$WEB_WINDOW_BIN" "$APPLICATIONS_DIR/$DESKTOP_FILE_NAME"
    rm -rf -- "$ENGINE_DIR" "$DATA_HOME/onca/onca.svg"
    if [ "$purge" -eq 1 ]; then
        rm -rf -- "$DATA_HOME/onca" "$CONFIG_HOME/onca" "$DATA_HOME/quadra" "$CONFIG_HOME/quadra" "$CACHE_HOME/quadra"
        say "Removed Onca binaries, engine, settings, and Roblox prefix data."
    else
        say "Removed Onca binaries, engine, and desktop entry (kept Roblox data and ~/.config/onca)."
    fi
    refresh_caches
}

parse_arguments() {
    while [ $# -gt 0 ]; do
        case $1 in
            --version)
                [ $# -ge 2 ] || fail "--version requires a release tag."
                tag=$2
                shift
                ;;
            --uninstall) action=uninstall ;;
            --purge) purge=1 ;;
            -h | --help)
                usage
                exit 0
                ;;
            *) fail "unknown option: $1 (try --help)" ;;
        esac
        shift
    done
}

main() {
    trap cleanup EXIT
    parse_arguments "$@"

    if [ "$action" = uninstall ]; then
        uninstall
        exit 0
    fi

    check_machine
    if [ -z "$tag" ]; then
        tag=$(latest_tag)
    fi
    check_tag "$tag"
    install_release
}

main "$@"
exit
