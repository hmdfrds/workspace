D=$(cygpath -m "$(dirname "$0")"); node "$D/make.mjs" $AREAS
for x in "$@"; do "/c/Program Files (x86)/Microsoft/Edge/Application/msedge.exe" --headless=new --disable-gpu --hide-scrollbars --user-data-dir="$D/profile" --force-device-scale-factor=2 --window-size=1440,900 --screenshot="$D/$x.png" "file:///$D/$x.html" >/dev/null 2>&1; done; ls -la "$D"/*.png
