# One mistake at a time, the right code first. A test that stays green with its mistake is worth nothing. plants.sh <group>
set -u
export BLOOD_TOOLCHAIN=local BLOOD_NO_VERDICT_CACHE=1
run() { blood test app -k "$1" --timeout 300 > out.txt 2>&1; }
bad=0
try() { # words of the test, file, from, to
  sed -i "s#$3#$4#" "$2"; if git diff --quiet -- "$2"; then echo "NOT PLANTED: $4"; bad=1; return; fi
  if run "$1"; then echo "NOT NOTICED: $4"; bad=1; elif ! grep -q " failed=[1-9]" out.txt; then echo "DOES NOT COMPILE: $4"; grep -m3 refused out.txt | cut -c1-300; bad=1; else echo "noticed: $4"; grep -m12 -E "fail|assert|field at|fields|error" out.txt | cut -c1-260; fi
  git checkout -q -- "$2"
}
E="in every small field of every place"; H="a button that is held down and left"; C="a click sets the caret in a field"
case $1 in
right) for t in "$E" "$H" "$C" "the beam"; do if run "$t"; then echo "right code, green: $t"; grep -E "passed|ok" out.txt | tail -1; else echo "RIGHT CODE IS RED: $t"; grep -vE "^ *$" out.txt | tail -60; bad=1; fi; done
  # How many fields it tries.
  try "$E" app/cursor_tests.blood "tried.len() >= 6" "tried.len() >= 600" ;;
shape) try "$E" app/cursor.blood " || (was is .Text \&\& scene.eph.grip is .Some(_))" ""
  try "$H" app/cursor.blood "was is .Text \&\& scene" "scene" ;;
search) try "$E" pkg/search/results.blood "            .Focus => .Send(.Focus { id })" "            .Focus | .Move => .Send(.Focus { id })"
  try "$C" pkg/search/results.blood "            .Focus => .Send(.Focus { id })" "            .Focus | .Down { .. } => .Send(.Focus { id })" ;;
quick) try "$E" app/quick.blood "        _ => .Pass" "        .Move => .Take, _ => .Pass"
  try "$E" pkg/search/tags.blood "                _ => .Pass" "                .Move => .Take, _ => .Pass" ;;
esac
exit $bad
