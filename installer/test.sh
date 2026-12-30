#!/usr/bin/env bash
# Tests of the wizard's own steps (install.sh) on macOS and Linux, in a few seconds. HOME is a temporary folder, and a
# stand-in for cargo "builds" a small script, so nothing is compiled and nothing on this computer changes.
# The real build and installation on all systems: .github/workflows/installer.yml.
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT
export HOME="$tmp/home with \$pecial \"chars\"" CARGO_HOME="$tmp/cargo" CARGO_TARGET_DIR="$tmp/target"
unset XDG_DATA_HOME
mkdir -p "$HOME/my \"models\"" "$CARGO_HOME/bin"
wizard="$here/install.sh" log="$tmp/log"

fake() { printf '#!/bin/sh\n%s\n' "$2" > "$CARGO_HOME/bin/$1"; chmod +x "$CARGO_HOME/bin/$1"; }
fake rustc 'echo "rustc 1.99.0 (test)"'
fake cargo 'mkdir -p "$CARGO_TARGET_DIR/release"
printf "#!/bin/sh\necho wolf\n" > "$CARGO_TARGET_DIR/release/mesh_viewer"
chmod +x "$CARGO_TARGET_DIR/release/mesh_viewer"'
# The other programs count as present: this test must not install packages.
fake cmake 'exit 0'
if [[ "$(uname)" == Linux ]]; then for p in c++ make pkg-config; do fake "$p" 'exit 0'; done; fi

fail() { echo "FAILED: $*"; echo "--- last output"; tail -40 "$log"; exit 1; }
pass() { echo "ok: $*"; }
run() { "$wizard" "$@" > "$log" 2>&1 < /dev/null; }

if [[ "$(uname)" == Darwin ]]; then
    app="$HOME/Applications/Mesh Viewer.app"
    program="$app/Contents/MacOS/mesh_viewer" catalog="$app/Contents/dnd/catalog.sqlite" data="$HOME/Library/Application Support/mesh_viewer"
else
    data="$HOME/.local/share/mesh_viewer"
    app="$data/bin" program="$data/bin/mesh_viewer" catalog="$data/dnd/catalog.sqlite"
fi
config="$HOME/.mesh_viewer.json"
library() { python3 -c 'import json, sys; print(json.load(open(sys.argv[1]))["recent_libraries"][0])' "$config"; }

run --check --no-python || fail "--check with everything present"
[[ ! -e $data && ! -e $config ]] || fail "--check changed something"
pass "--check changes nothing"

fake rustc 'echo "rustc 1.87.0 (test)"'
run --check --no-python && fail "Rust 1.87 was accepted"
fake rustc 'echo "rustc 1.99.0 (test)"'
pass "an old Rust is reported"

run --nonsense && fail "an unknown option was accepted"
run --yes --models "$tmp/nowhere" && fail "a missing models folder was accepted"
[[ ! -e $data ]] || fail "a wrong option changed something"
pass "wrong options stop before anything changes"

run --yes --no-python --models "$HOME/my \"models\"" || fail "installation"
[[ -x $program && -s $catalog ]] || fail "the program or its catalog is missing"
[[ "$(library)" == "$HOME/my \"models\"" ]] || fail "the library folder in the settings is $(library)"
if [[ "$(uname)" == Darwin ]]; then
    codesign --verify --deep --strict "$app" || fail "the signature of the app"
else
    [[ "$("$HOME/.local/bin/mesh-viewer")" == wolf ]] || fail "the command mesh-viewer"
    if command -v desktop-file-validate >/dev/null; then
        desktop-file-validate "$HOME/.local/share/applications/mesh-viewer.desktop" > "$log" 2>&1 || fail "the menu entry"
    fi
    # Start it as a desktop does, if GLib's launcher is here: the quoting of Exec= has to survive.
    if command -v gio >/dev/null; then
        gio launch "$HOME/.local/share/applications/mesh-viewer.desktop" > "$log" 2>&1 || fail "starting the menu entry"
    fi
fi
pass "installation, in a home folder with spaces and quotes"

echo '{"theme": "basic"}' > "$config"
run --yes --no-python --models "$HOME" || fail "second installation"
[[ "$(cat "$config")" == '{"theme": "basic"}' ]] || fail "an update changed the settings"
pass "an update keeps the settings"

run --yes --uninstall || fail "removal"
[[ ! -e $app && ! -e $data ]] || fail "something is left"
[[ -e $config && -d "$HOME/my \"models\"" ]] || fail "removal deleted settings or models"
[[ ! -L $HOME/.local/bin/mesh-viewer && ! -e $HOME/.local/share/applications/mesh-viewer.desktop ]] || fail "a link is left"
run --yes --uninstall || fail "removal when nothing is installed"
pass "removal keeps settings and models"

# Downloaded alone, without the source: it fetches the source itself, and updates it the second time.
cp "$wizard" "$tmp/alone.sh"
wizard="$tmp/alone.sh"
export MESH_VIEWER_REPO="file://$tmp/repo" MESH_VIEWER_REF=main
git init -q -b main "$tmp/repo"
mkdir -p "$tmp/repo/"{dnd,samples,installer,assets,tools}
( cd "$here/.."
  cp Cargo.toml "$tmp/repo/"; cp dnd/catalog.sqlite "$tmp/repo/dnd/"; cp samples/transparent_demo.3mf "$tmp/repo/samples/"
  cp installer/install.sh "$tmp/repo/installer/"; cp assets/icon.* "$tmp/repo/assets/"; cp tools/make_macos_app.sh "$tmp/repo/tools/" )
commit() { git -C "$tmp/repo" add -A; git -C "$tmp/repo" -c user.name=test -c user.email=test@localhost -c commit.gpgsign=false commit -qm "$1"; }
commit one
run --yes --no-python || fail "installation without the source"
echo new > "$tmp/repo/new"; commit two
run --yes --no-python || fail "update without the source"
[[ -x $program && -e $data/source/new ]] || fail "the source was not updated"
pass "it downloads and updates the source"

# With questions. expect is part of macOS; on Linux it is a package.
if command -v expect >/dev/null; then
    run --yes --uninstall; rm "$config"
    cat > "$tmp/dialog" <<'DIALOG'
set timeout 20
proc answer {question text} {
    expect {
        -ex $question {}
        timeout { puts "no question: $question"; exit 9 }
        eof { puts "ended before: $question"; exit 9 }
    }
    send -- "$text\r"
}
spawn [lindex $argv 0] --no-python
answer "Folder with your STL" "/no/such/folder"
answer "Folder with your STL" "~/my \"models\""
answer "Continue?" "what"
answer "Continue?" [lindex $argv 1]
expect eof
exit [lindex [wait] 3]
DIALOG
    code=0; expect "$tmp/dialog" "$wizard" n > "$log" 2>&1 || code=$?
    [[ $code == 1 ]] || fail "the answer no (code $code)"
    [[ ! -e $program && ! -e $config ]] || fail "the answer no installed something"
    expect "$tmp/dialog" "$wizard" "" > "$log" 2>&1 || fail "the dialog"
    [[ -x $program && "$(library)" == "$HOME/my \"models\"" ]] || fail "the dialog's answers were not used"
    pass "the questions"
else
    echo "skipped: the questions (expect is not installed)"
fi
echo "all passed"
