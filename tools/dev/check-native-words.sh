#!/usr/bin/env bash
#
# Every word that a native app asks for is in the catalog, and every word kept for them is asked for.
#
#   bash tools/dev/check-native-words.sh     # exit 1 and name every key that is not
#
# The apps in `ports/remote-native/` draw the sentences of the web pages, through `Words` in
# `crates/remote/km-remote-native`. A key is text there, so neither compiler sees a wrong one, and the
# app would draw it in `⟦brackets⟧`.
#
# **A key is found by how it is asked for: `words("some-key"`**, in Swift and in Kotlin. So a screen
# writes each key out, right after the bracket, and never builds one.
#
# The other way round, a key that starts with `native-` is there for the apps alone. The test in
# `km-remote-pages` that finds unused messages cannot see the apps, so this does.

set -euo pipefail

cd "$(dirname "${BASH_SOURCE[0]}")/../.."
[ -f Cargo.toml ] && [ -d crates ] || { echo "${0##*/}: not at the repository root -- landed in $PWD" >&2; exit 1; }

self='check-native-words'
export LC_ALL=C

catalog=crates/remote/km-remote-flows/i18n/en.ftl
known="$(sed -nE 's/^([a-z0-9-]+) =.*/\1/p' "$catalog" | sort -u)"

# `--others` as well, for a screen that is not committed yet.
asked="$(git ls-files --cached --others --exclude-standard -- \
    'ports/remote-native/*.swift' 'ports/remote-native/*.kt' \
  | while IFS= read -r file; do [ -f "$file" ] && cat "$file"; done \
  | grep -oE 'words\("[^"]*"' | sed -E 's/^words\("(.*)"$/\1/' | sort -u || true)"

if [ -z "$asked" ]; then
  echo "$self: found no key in ports/remote-native -- the search is broken" >&2
  exit 1
fi

missing="$(comm -23 <(printf '%s\n' "$asked") <(printf '%s\n' "$known"))"
unused="$(comm -13 <(printf '%s\n' "$asked") <(printf '%s\n' "$known" | grep '^native-' || true))"

if [ -n "$missing" ]; then
  echo "$self: an app asks for these, and $catalog does not have them:" >&2
  printf '%s\n' "$missing" | sed 's/^/  /' >&2
fi
if [ -n "$unused" ]; then
  echo "$self: these are in $catalog for the native apps, and no app asks for them:" >&2
  printf '%s\n' "$unused" | sed 's/^/  /' >&2
fi
[ -z "$missing$unused" ] || exit 1

echo "$self: $(printf '%s\n' "$asked" | wc -l | tr -d ' ') keys, all in the catalog"
