# Each way to choose words in a field is left out of the test's hands once: the test has to go red at its step. The right code first.
set -u
export BLOOD_NO_VERDICT_CACHE=1
bad=0; cp app/find_tests.blood right.txt
one() { # name, green or red
  blood test app -k "the mouse chooses words" --timeout 120 > out.txt 2>&1 && is=green || is=red
  echo "$1: $is"; grep -E "assert failed|passed=" out.txt | cut -c1-230; [ "$is" = "$2" ] || bad=1
}
plant() { sed -i "$2" app/find_tests.blood; cmp -s app/find_tests.blood right.txt && { echo "NOT PLANTED: $1"; bad=1; }; one "$1" red; cp right.txt app/find_tests.blood; }
one "right code" green
plant "nothing is pulled" 's/if pull { d.give(.Move/if false { d.give(.Move/'
plant "never a second press" 's/for _ in 0\.\.often {/for _ in 0..std.num.min(often, 1) {/'
plant "never a third press" 's/for _ in 0\.\.often {/for _ in 0..std.num.min(often, 2) {/'
exit $bad
