#!/usr/bin/env bash
# Runs the tests whose names begin with "$1", in every part that has one, and fails unless each of them ran: one that was
# skipped or not found is a fault here (issues #636 and #671).
set -euo pipefail
# They ask something outside of the code, so an answer of an earlier run says nothing.
export BLOOD_NO_VERDICT_CACHE=1
said=$(mktemp)
names=$(git grep -h "^test \"$1" -- '*_tests.blood' | wc -l)
blood test $(git grep -l "^test \"$1" -- '*_tests.blood' | xargs -n1 dirname | sort -u) -k "$1" --timeout "$2" --slowest 10 | tee "$said"
ran=$(grep -oE 'passed=[0-9]+' "$said" | awk -F= '{ n += $2 } END { print n + 0 }')
echo "$ran of $names ran"
[ "$names" -gt 0 ] && [ "$ran" -eq "$names" ]
