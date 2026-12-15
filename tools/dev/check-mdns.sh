#!/usr/bin/env bash
#
# One function opens every mDNS daemon, and this is what keeps that true.
#
#   bash tools/dev/check-mdns.sh                   # exit 1 and name every escape
#
# `mdns_sd::ServiceDaemon::new` binds UDP `0.0.0.0:5353` and `[::]:5353`, which is what Windows
# Firewall answers with a dialog and a rule keyed on the full image path. The function that opens
# one is `sm-discover`'s now, in songmachine-lib, and it honours the opt-out variable of the
# `Service` it is handed. So this repository opens no daemon itself, and reaches `sm-discover`
# through `km_api::discover` alone, whose `SERVICE` names `KM_NO_MDNS`. A second caller would be a
# switch honoured in three places out of four, and the symptom is a prompt months later that nobody
# connects to the setting.
#
# The standing decision is `KM_NO_MDNS declines the multicast socket, and one function honours it`
# in docs/decisions/api-and-network.md, and the test half is `No test binds a non-loopback address`
# in CONTRIBUTING.md.
#
# **It matches by shape, so it is a floor rather than a pass.** Lines that begin with `//` are
# skipped, because the rule is discussed in prose in several files and a check that forbade naming
# it would forbid its own rationale -- so a call written after a comment on the same line escapes.
# It cannot see a `#[cfg(test)]` block inside a `src` file either.
#
# `task check` runs it with the other text checks, ahead of fmt, because it reads the tree and says
# one line. CI runs it in the `guards` job.

set -euo pipefail

cd "$(dirname "${BASH_SOURCE[0]}")/../.."
[ -f Cargo.toml ] && [ -d crates ] || { echo "${0##*/}: not at the repository root -- landed in $PWD" >&2; exit 1; }

self='check-mdns'
owner='crates/machine/km-api/src/discover.rs'
found=0

fail() {
  printf '%s: %s\n' "$self" "$1" >&2
  found=1
}

# Every tracked Rust file, so a crate added outside the workspace is covered too. One `git grep` per
# question rather than a `grep` per file: a fork per file is most of a minute on Windows.
#
# Each hit is `path:line:text`. Dropping a hit whose text starts with `//` drops doc comments and
# ordinary ones together, which is what lets the files that explain this rule go on explaining it.
code_hits() {
  git grep -n "$@" -- '*.rs' 2>/dev/null | grep -Ev '^[^:]*:[0-9]+:[[:space:]]*//' || true
}

# -- No daemon of our own, and sm-discover through one module -------------------------------------

while IFS= read -r hit; do
  [ -n "$hit" ] || continue
  fail "${hit%%:*}:$(cut -d: -f2 <<< "$hit") opens an mDNS daemon; go through km_api::discover, which hands sm-discover the SERVICE"
done <<< "$(code_hits -e 'ServiceDaemon::new')"

reached=0
while IFS= read -r hit; do
  [ -n "$hit" ] || continue
  if [ "${hit%%:*}" = "$owner" ]; then
    reached=1
    continue
  fi
  fail "${hit%%:*}:$(cut -d: -f2 <<< "$hit") names sm_discover; use km_api::discover, so every call carries its SERVICE"
done <<< "$(code_hits -e 'sm_discover')"

if [ "$reached" -eq 0 ]; then
  fail "$owner no longer reaches sm_discover; it is the one module that does"
fi

# -- ...and the locators a test may not reach for -------------------------------------------------

# The other half of the invariant, and the half that was obeyed wrongly: a browse opens the same
# socket a bind does, so a test that builds a watcher or a real locator raises the same dialog
# without ever naming an address. Tests drive a `Registry` by hand and pass `find::NoLocator`.
while IFS= read -r hit; do
  [ -n "$hit" ] || continue
  case "${hit%%:*}" in
    */tests/*|tests/*|*/tests.rs|tests.rs|*/testing.rs|testing.rs) ;;
    *) continue ;;
  esac
  fail "${hit%%:*}:$(cut -d: -f2 <<< "$hit") opens a browse from a test; pass find::NoLocator or drive a Registry"
done <<< "$(code_hits -e 'Watcher::start' -e 'Mdns::new' -e 'discover::browse')"

if [ "$found" -ne 0 ]; then
  printf '\n%s\n' "sm-discover opens every daemon, reached through km_api::discover so that KM_NO_MDNS
means one thing -- 'KM_NO_MDNS declines the multicast socket, and one function honours it' in
docs/decisions/api-and-network.md." >&2
  exit 1
fi

echo "$self: clean, no daemon of our own, sm-discover through km_api::discover, and no test browses"
