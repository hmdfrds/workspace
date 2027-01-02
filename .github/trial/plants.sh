# One mistake at a time, the right code first. A test that stays green with its mistake is worth nothing.
set -u
run() { blood test "$1" -k "$2" --timeout 120 > out.txt 2>&1; }
bad=0
try() { # part, words of the test, file, from, to
  sed -i "s|$4|$5|" "$3"; if git diff --quiet -- "$3"; then echo "NOT PLANTED: $3"; bad=1; return; fi
  if run "$1" "$2"; then echo "NOT NOTICED: $5"; bad=1; else echo "noticed: $5"; grep -m4 -E "fail|assert|left|right" out.txt | cut -c1-240; fi
  git checkout -q -- "$3"
}
export BLOOD_TOOLCHAIN=local BLOOD_NO_VERDICT_CACHE=1
for t in "pkg/repo|nobody can be sure" "pkg/sent|the same line is given once" "app|the mouse chooses words"; do
  if run "${t%%|*}" "${t#*|}"; then echo "right code, green: $t"; grep -E "passed|ok" out.txt | tail -1; else echo "RIGHT CODE IS RED: $t"; tail -30 out.txt; bad=1; fi
done
try pkg/repo "nobody can be sure" pkg/repo/settings.blood ", documents: .Stream" ""
try pkg/sent "the same line is given once" pkg/sent/line.blood "markdown.known_by(words) == markdown.known_by(others)" "words == others"
try app "the mouse chooses words" pkg/search/results.blood "            .Focus => .Send(.Focus { id })" "            .Focus \| .Down { .. } => .Send(.Focus { id })"
try app "the mouse chooses words" pkg/search/results.blood "            .Focus => .Send(.Focus { id })" "            .Focus \| .Move => .Send(.Focus { id })"
exit $bad
