#!/usr/bin/env bash
# No value of the lab this was built in, in a tracked file (and none in a file staged or new, not ignored).
#
#   tests/no_lab_values_test.sh              # every file git tracks, staged or new
#   tests/no_lab_values_test.sh PATH ...     # only these files
#   tests/no_lab_values_test.sh --self-test  # proves the test catches a value and lets the allowed names through
#
# Looks, ignoring case, for the lab's addresses (10.42., 192.168.1., 172.31.99.), its domains and names
# (wiscovitch, sexbobomb, labx, "wisco" followed by a letter, tech@) and a 12-digit number standing alone (not inside a
# word or a hash: a lock file's checksums hold such runs).
# Let through, because the repo has to name itself: its own name, its address on GitHub and its author's name. They
# are taken out of each line before it is looked at, so a line holding one of them and a value is still a hit.
# This file itself is let through: it has to name what it looks for.
# Exit: 0 nothing found; 1 found (each hit printed as file:line:text); 2 not inside a git checkout.
set -euo pipefail

pattern='10\.42\.|192\.168\.1\.|172\.31\.99\.|wiscovitch|sexbobomb|wisco[a-z]|labx|tech@|(^|[^0-9a-z])[0-9]{12}([^0-9a-z]|$)'
allowed=(
  -e 's#leewiscovitch/wiscosketch##gI'
  -e 's#Lee Wiscovitch##gI'
  -e 's#wiscosketch##gI'
)
self='tests/no_lab_values_test.sh'

scan() {
  local f n hits=0
  for f in "$@"; do
    [ "$f" = "$self" ] && continue
    [ -f "$f" ] || continue
    grep -Iq '' "$f" || continue   # binary or empty: nothing to read
    while IFS= read -r n; do
      printf '%s:%s:%s\n' "$f" "$n" "$(sed -n "${n}p" "$f")"
      hits=1
    done < <(sed -E "${allowed[@]}" "$f" | grep -nEi "$pattern" | cut -d: -f1 || true)
  done
  return $hits
}

if [ "${1:-}" = "--self-test" ]; then
  t=$(mktemp -d); trap 'rm -rf "$t"' EXIT
  printf 'wiscosketch by Lee Wiscovitch\n' > "$t/clean"
  printf 'the server at 10.42.20.5\n' > "$t/address"
  printf 'wiscosketch on wiscothinkx\n' > "$t/name"
  printf 'account 123456789012 here\n' > "$t/account"
  printf 'checksum ab123456789012cd\n' > "$t/hash"
  scan "$t/clean" > /dev/null || { echo "self-test: a clean file failed"; exit 1; }
  scan "$t/address" > /dev/null && { echo "self-test: an address passed"; exit 1; }
  scan "$t/name" > /dev/null && { echo "self-test: a host's name passed"; exit 1; }
  scan "$t/account" > /dev/null && { echo "self-test: a 12-digit number passed"; exit 1; }
  scan "$t/hash" > /dev/null || { echo "self-test: 12 digits inside a hash failed"; exit 1; }
  echo "self-test ok"; exit 0
fi

cd "$(git rev-parse --show-toplevel 2>/dev/null)" || { echo "no_lab_values_test: not in a git checkout" >&2; exit 2; }
bash "$self" --self-test >/dev/null || { bash "$self" --self-test; exit 1; }
if [ $# -gt 0 ]; then files=("$@"); else mapfile -t files < <(git ls-files --cached --others --exclude-standard); fi
if scan "${files[@]}"; then echo "no_lab_values_test: ok (${#files[@]} files)"; else
  echo "no_lab_values_test: FAILED, a value that must not be here (above)" >&2; exit 1; fi
