# Makes 1-map.png to 5-notes.png beside this file. Needs node, Edge and the gpui-kit 1.1.0 clone.
H=$(cygpath -m "$(dirname "$0")"); T=$(cygpath -m "$(mktemp -d)")
node "$H/make.mjs" C:/Users/Firda/src/gpui-kit-v1.1.0/crates/assets/assets/icons "$T" || exit 1
for x in 1-map 2-zoom 3-tasks 4-wiki 5-notes; do "/c/Program Files (x86)/Microsoft/Edge/Application/msedge.exe" --headless=new --disable-gpu --hide-scrollbars --user-data-dir="$T/p" --force-device-scale-factor=1.25 --window-size=1536,960 --screenshot="$H/$x.png" "file:///$T/${x%%-*}.html" >/dev/null 2>&1; done; ls "$H"
