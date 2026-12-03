#!/bin/sh
# Build the wheel and install the GNOME extension for the current user.
# Needs: cargo, libgtk-4-dev, python3-venv. Run from anywhere; keep this folder afterwards.
set -eu
here=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$here/../.." && pwd)
venv="$root/.build/venv"
target="${XDG_DATA_HOME:-$HOME/.local/share}/gnome-shell/extensions/roda-conversora@local"

[ -x "$venv/bin/python" ] || python3 -m venv "$venv"
"$venv/bin/pip" install -q Pillow==13.0.0 pypdf==6.21.1
cargo build --release --locked --manifest-path "$here/wheel/Cargo.toml"

mkdir -p "$target"
cp "$here/extension/metadata.json" "$here/extension/extension.js" "$target/"
python3 -c 'import json,sys; json.dump(sys.argv[1:], sys.stdout)' \
    "$here/wheel/target/release/roda-conversora" "$venv/bin/python" "$here/convert.py" > "$target/command.json"
echo "Instalado. Saia e entre na sessão, depois rode: gnome-extensions enable roda-conversora@local"
