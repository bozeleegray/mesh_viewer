#!/usr/bin/env bash
# Setup wizard for Mesh Viewer on macOS and Linux (Windows: install.ps1). See installer/README.md.
# Installs for the current user only; administrator rights are used for nothing but the system's package manager.
# Works with the bash 3.2 of macOS.
set -euo pipefail

REPO="${MESH_VIEWER_REPO:-https://github.com/bozeleegray/mesh_viewer.git}"
REF="${MESH_VIEWER_REF:-main}"
MIN_RUST_MINOR=88   # the newest one a package in Cargo.lock asks for (image); also in install.ps1 and README.md
NEED_GB=8           # free space for the build

usage() {
    cat <<'USAGE'
Setup wizard for Mesh Viewer (macOS and Linux)

  install.sh                 asks what it needs to know, then installs or updates
  install.sh --check         only reports what is present and missing; changes nothing
  install.sh --uninstall     removes the program; keeps your models, tags and settings

  --yes            no questions: install what is missing, use the defaults
  --models FOLDER  library folder to open at the first start
  --no-python      do not install Python (it is needed for D&D items that are still modeled in Python)
  --help           this text
USAGE
}

# ---- output and questions ----

if [[ -t 1 ]]; then B=$'\033[1m' G=$'\033[32m' Y=$'\033[33m' R=$'\033[31m' N=$'\033[0m'; else B='' G='' Y='' R='' N=''; fi
step() { printf '\n%s== %s ==%s\n' "$B" "$*" "$N"; }
ok()   { printf '  %s[ok]%s %s\n' "$G" "$N" "$*"; }
miss() { printf '  %s[missing]%s %s\n' "$Y" "$N" "$*"; }
note() { printf '  %s\n' "$*"; }
die()  { printf '\n%sStopped:%s %s\n' "$R" "$N" "$*" >&2; exit 1; }

# Answers come from the terminal, also when the script itself comes through a pipe (curl ... | bash).
open_answers() {
    if [[ -t 0 ]]; then exec 3<&0
    elif (exec </dev/tty) 2>/dev/null; then exec 3</dev/tty
    else die "there is no terminal to ask questions on. Add --yes to use the defaults."; fi
}
ask() {   # ask QUESTION -> $REPLY
    printf '%s ' "$1"
    IFS= read -r REPLY <&3 || die "no answer"
}
confirm() {   # confirm QUESTION [y|n]; the default answer is yes
    [[ $YES == 1 ]] && return 0
    local def="${2:-y}" hint='[Y/n]'
    [[ $def == n ]] && hint='[y/N]'
    while :; do
        ask "$1 $hint"
        case "${REPLY:-$def}" in [Yy]|[Yy][Ee][Ss]) return 0 ;; [Nn]|[Nn][Oo]) return 1 ;; esac
        echo "Please answer y or n."
    done
}

# ---- what is there ----

have() { command -v "$1" >/dev/null 2>&1; }

rust_ok() {
    local v
    v="$(rustc --version 2>/dev/null)" && have cargo || return 1
    [[ "$v" =~ ^rustc\ ([0-9]+)\.([0-9]+) ]] || return 1
    (( BASH_REMATCH[1] > 1 || BASH_REMATCH[2] >= MIN_RUST_MINOR ))
}
# The macOS stand-ins for git, c++ and python3 open a dialog when the command line tools are absent; ask xcode-select first.
compiler_ok() {
    if [[ $OS == macos ]]; then xcode-select -p >/dev/null 2>&1; else have c++ && have make; fi
}
git_ok() {
    if [[ $OS == macos && "$(command -v git)" == /usr/bin/git ]]; then compiler_ok; else have git; fi
}
libs_ok() { [[ $OS == macos ]] || { have pkg-config && pkg-config --exists gtk+-3.0 xkbcommon wayland-client 2>/dev/null; }; }
python_ok() {
    local p
    for p in python3 /opt/homebrew/bin/python3 /usr/local/bin/python3; do
        have "$p" || continue
        [[ $OS == macos && "$(command -v "$p")" == /usr/bin/python3 ]] && ! compiler_ok && continue
        "$p" -c 'import sys, venv, ensurepip; sys.exit(sys.version_info < (3, 9))' >/dev/null 2>&1 && return 0
    done
    return 1
}

report() {   # report LABEL TEST; adds to $MISSING
    if "$2"; then ok "$1"; else miss "$1"; MISSING="$MISSING $2"; fi
}
cmake_ok() { have cmake; }
survey() {
    MISSING=''
    report "C++ compiler" compiler_ok
    report "git" git_ok
    report "CMake" cmake_ok
    [[ $OS == linux ]] && report "GTK 3, xkbcommon and Wayland development files" libs_ok
    report "Rust 1.$MIN_RUST_MINOR or newer" rust_ok
    if [[ $PYTHON == 1 ]]; then report "Python 3.9 or newer, with venv (optional)" python_ok; fi
}
needs() { case " $MISSING " in *" $1 "*) return 0 ;; esac; return 1; }

# ---- installing what is missing ----

as_root() {
    if [[ $(id -u) == 0 ]]; then "$@"
    elif have sudo; then sudo "$@"
    else die "administrator rights are needed for: $*
Run that as root, then start this wizard again."; fi
}

linux_packages() {   # sets PM and PKGS
    PM='' PKGS=''
    if have apt-get; then
        PM=apt PKGS="build-essential cmake git pkg-config curl ca-certificates libgtk-3-dev libxkbcommon-dev libwayland-dev"
        [[ $PYTHON == 1 ]] && PKGS="$PKGS python3 python3-venv"
    elif have dnf; then
        PM=dnf PKGS="gcc-c++ make cmake git pkgconf-pkg-config curl gtk3-devel libxkbcommon-devel wayland-devel"
        [[ $PYTHON == 1 ]] && PKGS="$PKGS python3"
    elif have pacman; then
        PM=pacman PKGS="base-devel cmake git pkgconf curl gtk3 libxkbcommon wayland"
        [[ $PYTHON == 1 ]] && PKGS="$PKGS python"
    elif have zypper; then
        PM=zypper PKGS="gcc-c++ make cmake git pkg-config curl gtk3-devel libxkbcommon-devel wayland-devel"
        [[ $PYTHON == 1 ]] && PKGS="$PKGS python3"
    fi
    return 0
}

install_linux_packages() {
    linux_packages
    [[ -n $PM ]] || die "no supported package manager (apt, dnf, pacman, zypper) was found.
Install a C++ compiler, make, CMake, git, pkg-config, curl and the development files of GTK 3, xkbcommon and Wayland,
then start this wizard again."
    note "With $PM, as administrator: $PKGS"
    confirm "Install these packages?" || die "the packages are needed to build Mesh Viewer."
    # $PKGS is a list of words
    # shellcheck disable=SC2086
    case $PM in
        apt)    as_root apt-get update && as_root env DEBIAN_FRONTEND=noninteractive apt-get install -y $PKGS ;;
        dnf)    as_root dnf install -y $PKGS ;;
        pacman) as_root pacman -S --needed --noconfirm $PKGS ;;
        zypper) as_root zypper --non-interactive install $PKGS ;;
    esac || die "$PM could not install the packages (its message is above).
If it could not find or download a package, update the system first, then start this wizard again."
}

install_macos_tools() {
    if needs compiler_ok; then
        note "Apple's command line tools are missing. macOS opens a window to install them."
        confirm "Open it now?" || die "the command line tools are needed. Install them with: xcode-select --install"
        xcode-select --install 2>/dev/null || true
        if [[ $YES == 1 ]]; then die "finish the installation in that window, then start this wizard again."; fi
        until compiler_ok; do ask "Press Return when that installation has finished (Ctrl-C stops):"; done
    fi
    local pkgs=''
    needs cmake_ok && pkgs="cmake"
    needs python_ok && ! python_ok && pkgs="$pkgs python"
    [[ -n $pkgs ]] || return 0
    if ! have brew; then
        note "Homebrew (https://brew.sh) is used to install: $pkgs. It is not on this Mac."
        confirm "Install Homebrew? Its installer asks for your password." \
            || die "install $pkgs yourself (CMake: https://cmake.org/download), then start this wizard again."
        fetch https://raw.githubusercontent.com/Homebrew/install/HEAD/install.sh "$TMP/brew.sh"
        if [[ $YES == 1 ]]; then NONINTERACTIVE=1 /bin/bash "$TMP/brew.sh"; else /bin/bash "$TMP/brew.sh" <&3; fi \
            || die "Homebrew could not be installed (its message is above)."
        add_paths
    fi
    note "With Homebrew: $pkgs"
    # shellcheck disable=SC2086
    brew install $pkgs || die "Homebrew could not install $pkgs (its message is above)."
}

fetch() {   # fetch URL FILE
    curl --proto '=https' --tlsv1.2 -fsSL --retry 3 -o "$2" "$1" || die "could not download $1. Check the internet connection."
}

install_rust() {
    if have rustup; then
        note "With rustup: the current stable Rust. Your default toolchain stays as it is."
        confirm "Install it?" || die "Rust 1.$MIN_RUST_MINOR or newer is needed."
        rustup toolchain install stable --profile minimal || die "rustup could not install Rust (its message is above)."
        export RUSTUP_TOOLCHAIN=stable
    else
        note "From https://rustup.rs, into ${CARGO_HOME:-$HOME/.cargo} and ${RUSTUP_HOME:-$HOME/.rustup}. Your shell's start files are not changed."
        confirm "Install Rust?" || die "Rust 1.$MIN_RUST_MINOR or newer is needed."
        fetch https://sh.rustup.rs "$TMP/rustup.sh"
        # An older Rust from the package manager may stay: this one comes first on the wizard's PATH.
        RUSTUP_INIT_SKIP_PATH_CHECK=yes sh "$TMP/rustup.sh" -y --profile minimal --no-modify-path \
            || die "Rust could not be installed (the message is above)."
    fi
    add_paths   # its folder may not have existed before
    rust_ok || die "Rust was installed but does not answer: $(rustc --version 2>&1 || true)"
}

# Programs installed a moment ago, or missing from the PATH of this terminal.
add_paths() {
    local d
    for d in /usr/local/bin /opt/homebrew/bin "${CARGO_HOME:-$HOME/.cargo}/bin"; do
        [[ -d $d ]] && PATH="$d:$PATH"
    done
    export PATH
    hash -r
}

# ---- source, build, install ----

get_source() {   # sets SRC
    local here=''
    [[ -n ${BASH_SOURCE[0]:-} && -f ${BASH_SOURCE[0]} ]] && here="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
    if [[ -n $here && -f $here/Cargo.toml ]] && grep -q '^name = "mesh_viewer"' "$here/Cargo.toml"; then
        SRC="$here"
        ok "this copy of the source: $SRC"
        return
    fi
    SRC="$DATA/source"
    if [[ -d $SRC/.git ]]; then
        note "Updating $SRC"
        { git -C "$SRC" fetch --depth 1 "$REPO" "$REF" && git -C "$SRC" checkout -q --detach FETCH_HEAD; } \
            || die "could not update $SRC. If you changed files there, move them away; otherwise delete the folder and try again."
    else
        note "Downloading $REPO to $SRC"
        mkdir -p "$DATA"
        git clone --depth 1 --branch "$REF" "$REPO" "$SRC" || die "could not download the source. Check the internet connection."
    fi
}

check_room() {
    local dir="$1" kb mem='' key _   # without awk, which minimal systems lack
    while [[ ! -d $dir ]]; do dir="$(dirname "$dir")"; done
    kb="$(df -Pk "$dir" | { read -r _; read -r _ _ _ kb _; echo "$kb"; })"
    if (( kb / 1048576 >= NEED_GB )); then ok "$(( kb / 1048576 )) GB free on the disk"
    else note "${Y}Only $(( kb / 1048576 )) GB free; the build may need up to $NEED_GB GB.${N}"; fi
    if [[ $OS == macos ]]; then mem="$(( $(sysctl -n hw.memsize) / 1073741824 ))"
    else
        while read -r key mem _; do [[ $key == MemTotal: ]] && break; done < /proc/meminfo
        mem=$(( (mem + 524288) / 1048576 ))
    fi
    if (( mem >= 8 )); then ok "$mem GB memory"
    else note "${Y}$mem GB memory: the build may run out. 8 GB or more is recommended.${N}"; fi
}

build() {
    note "The first build takes long: all D&D models are part of the program. Later ones only build what changed."
    # Fixed here, so that the program is found whatever cargo's own configuration says.
    export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$SRC/target}"
    (cd "$SRC" && cargo build --release --locked -p mesh_viewer) || die "the build failed; the compiler's message is above.
\"Killed\" or \"signal: 9\" means that the memory ran out: close other programs and try again."
    BIN="$CARGO_TARGET_DIR/release/mesh_viewer"
    [[ -x $BIN ]] || die "the build did not produce $BIN"
}

desktop_quote() { printf '"%s"' "$(printf '%s' "$1" | sed -e 's/[\\"`$]/\\&/g' -e 's/\\/\\\\/g' -e 's/%/%%/g')"; }

install_linux() {
    mkdir -p "$DATA/bin" "$DATA/dnd" "$DATA/samples" "$LINK_DIR" "$(dirname "$DESKTOP")" "$(dirname "$ICON")"
    # Beside it first, then renamed: this also works while the old version is open.
    cp "$BIN" "$DATA/bin/mesh_viewer.new" && mv -f "$DATA/bin/mesh_viewer.new" "$DATA/bin/mesh_viewer"
    cp "$SRC/dnd/catalog.sqlite" "$DATA/dnd/catalog.sqlite.new" && mv -f "$DATA/dnd/catalog.sqlite.new" "$DATA/dnd/catalog.sqlite"
    cp "$SRC/samples/transparent_demo.3mf" "$DATA/samples/"
    if [[ "$SRC/installer/install.sh" -ef "$DATA/install.sh" ]]; then :; else cp "$SRC/installer/install.sh" "$DATA/install.sh"; fi
    cp "$SRC/assets/icon.png" "$ICON"
    if [[ -e $LINK && ! -L $LINK ]]; then note "${Y}$LINK is another file and stays as it is.${N}"
    else ln -sfn "$DATA/bin/mesh_viewer" "$LINK"; fi
    cat > "$DESKTOP" <<ENTRY
[Desktop Entry]
Type=Application
Name=Mesh Viewer
Comment=View STL and 3MF models
Exec=$(desktop_quote "$DATA/bin/mesh_viewer") %f
Icon=$ICON
Terminal=false
Categories=Graphics;3DGraphics;Viewer;
MimeType=model/stl;model/3mf;application/vnd.ms-package.3dmanufacturing-3dmodel+xml;
ENTRY
    if have update-desktop-database; then update-desktop-database "$(dirname "$DESKTOP")" 2>/dev/null || true; fi
    PROGRAM="$DATA/bin/mesh_viewer"
    ok "program: $PROGRAM"
    ok "menu entry: Mesh Viewer"
    [[ -L $LINK ]] && ok "command: mesh-viewer"
    case ":$USER_PATH:" in *":$LINK_DIR:"*) ;; *) note "$LINK_DIR is not on your PATH; add it to use the command mesh-viewer." ;; esac
}

install_macos() {
    mkdir -p "$APPS"
    "$SRC/tools/make_macos_app.sh" "$APPS"
    # The program looks for dnd/catalog.sqlite in the folders above itself. Signed again, as the app has changed.
    mkdir -p "$APP/Contents/dnd"
    cp "$SRC/dnd/catalog.sqlite" "$APP/Contents/dnd/catalog.sqlite"
    codesign --force --sign - "$APP"
    PROGRAM="$APP/Contents/MacOS/mesh_viewer"
    ok "program: $APP"
}

try_program() {
    # Needs no window. It fails when a system library is missing.
    "$PROGRAM" --dnd-model list > "$TMP/models" || die "the installed program does not start: $PROGRAM"
    ok "the program starts"
}

json_string() { printf '"%s"' "$(printf '%s' "$1" | sed -e 's/\\/\\\\/g' -e 's/"/\\"/g')"; }

configure() {
    if [[ -e $CONFIG ]]; then
        ok "your settings are kept: $CONFIG"
        if [[ -n $MODELS ]]; then note "Open $MODELS in the program: File > Open folder."; fi
    elif [[ -n $MODELS ]]; then
        printf '{\n  "recent_libraries": [%s]\n}\n' "$(json_string "$MODELS")" > "$CONFIG"
        ok "library folder: $MODELS"
    else
        ok "no library folder yet; choose one in the program: File > Open folder"
    fi
}

full_path() {   # a folder as typed: ~, or relative to the current folder
    local p="$1"
    # shellcheck disable=SC2088
    case "$p" in '~') p="$HOME" ;; '~/'*) p="$HOME/${p#\~/}" ;; esac
    [[ -d $p ]] && (cd "$p" && pwd)
}

ask_models() {
    [[ -e $CONFIG || -n $MODELS || $YES == 1 ]] && return
    echo
    while :; do
        ask "Folder with your STL and 3MF models (Return: choose later in the program):"
        [[ -z $REPLY ]] && return
        MODELS="$(full_path "$REPLY")" && return
        echo "There is no folder $REPLY."
    done
}

uninstall() {
    step "Remove Mesh Viewer"
    local found='' f
    for f in "$DATA/bin" "$DATA/dnd" "$DATA/samples" "$DATA/install.sh" "$DATA/source" "$APP" "$DESKTOP" "$ICON"; do
        [[ -n $f && -e $f ]] && { note "$f"; found=1; }
    done
    if [[ -n $LINK && -L $LINK && "$(readlink "$LINK")" == "$DATA/bin/mesh_viewer" ]]; then note "$LINK"; found=1; else LINK=''; fi
    [[ -n $found ]] || { note "It is not installed for this user."; return; }
    confirm "Remove these?" n || die "nothing was removed."
    for f in "$DATA/bin" "$DATA/dnd" "$DATA/samples" "$DATA/install.sh" "$DATA/source" "$APP" "$DESKTOP" "$ICON" "$LINK"; do
        [[ -n $f ]] && rm -rf -- "$f"
    done
    rmdir "$DATA" 2>/dev/null || true
    ok "removed"
    note "Kept: your models and their tags, $CONFIG, ~/.mesh_viewer_dnd.sqlite (campaigns),"
    note "Rust and the other packages. They may be used by other programs."
}

# Read completely before anything runs, also through a pipe.
main() {
    YES=0 MODE=install MODELS='' PYTHON=1
    while (( $# )); do
        case "$1" in
            --yes|-y) YES=1 ;;
            --check) MODE=check ;;
            --uninstall) MODE=uninstall ;;
            --no-python) PYTHON=0 ;;
            --models) (( $# > 1 )) || die "--models needs a folder"
                      MODELS="$(full_path "$2")" || die "there is no folder $2"; shift ;;
            --help|-h) usage; exit 0 ;;
            *) usage >&2; die "unknown option $1" ;;
        esac
        shift
    done

    CONFIG="$HOME/.mesh_viewer.json"
    APP='' DESKTOP='' ICON='' LINK='' LINK_DIR=''
    case "$(uname -s)" in
        Darwin) OS=macos
            DATA="$HOME/Library/Application Support/mesh_viewer" APPS="$HOME/Applications"
            APP="$APPS/Mesh Viewer.app" ;;
        Linux) OS=linux
            local share="${XDG_DATA_HOME:-$HOME/.local/share}"
            DATA="$share/mesh_viewer" LINK_DIR="$HOME/.local/bin"
            LINK="$LINK_DIR/mesh-viewer" DESKTOP="$share/applications/mesh-viewer.desktop"
            ICON="$share/icons/hicolor/256x256/apps/mesh-viewer.png" ;;
        *) die "this script is for macOS and Linux. On Windows, start installer\\install.cmd." ;;
    esac
    if [[ $(id -u) == 0 && -n ${SUDO_USER:-} ]]; then die "start the wizard without sudo; it asks for administrator rights itself."; fi

    [[ $YES == 1 || $MODE == check ]] || open_answers
    if [[ $MODE == uninstall ]]; then uninstall; return; fi

    TMP="$(mktemp -d)"
    trap 'rm -rf "$TMP"' EXIT
    USER_PATH="$PATH"
    add_paths

    printf '%sMesh Viewer setup%s\n' "$B" "$N"
    step "1/5 This computer"
    ok "$OS, $(uname -m)"
    check_room "$DATA"
    survey
    if [[ $MODE == check ]]; then
        [[ -z $MISSING ]] && { echo; echo "Everything is there."; return; }
        echo; echo "The wizard installs what is missing."
        [[ $MISSING == " python_ok" ]] || exit 1
        return
    fi
    ask_models
    echo
    note "Mesh Viewer is built from source and installed for you alone, in"
    note "${APP:-$DATA}"
    confirm "Continue?" || die "nothing was installed."

    step "2/5 Required programs"
    if [[ $OS == macos ]]; then install_macos_tools
    elif needs compiler_ok || needs git_ok || needs cmake_ok || needs libs_ok || needs python_ok; then install_linux_packages; fi
    needs rust_ok && install_rust
    if [[ -n $MISSING ]]; then
        survey
        [[ -z $MISSING || $MISSING == " python_ok" ]] || die "something is still missing, see the list above."
    else ok "nothing to install"; fi

    step "3/5 Source"
    get_source
    step "4/5 Build"
    build
    step "5/5 Install"
    "install_$OS"
    try_program
    configure

    step "Mesh Viewer is installed"
    if [[ $OS == macos ]]; then note "Start it from the Applications folder in your home folder, or with Spotlight."
    else note "Start it from the applications menu, or with: mesh-viewer"; fi
    [[ $PYTHON == 1 ]] && note "Items still modeled in Python need more packages: \"Set up Python\" in the program installs them."
    note "To update, get the new source and start this wizard again. To remove it: install.sh --uninstall"
}

main "$@"
