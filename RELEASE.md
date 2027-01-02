# Cutting a release

The order to do it in. Each step names the document that holds the detail, because a second copy of
a command list goes stale against the first. [`BUILDING.md`](BUILDING.md) is the command reference,
and this is the sequence.

A release raises the **minor** number and zeroes the patch: one number covers every program here, so
they all move together. See
[`One version number for the whole repository`](docs/decisions/repository.md#one-version-number-for-the-whole-repository).

## 1. Write down what changed

The entries are already written, a file each in [`changelog.d/`](changelog.d/). Gather them into
[`CHANGELOG.md`](CHANGELOG.md):

```sh
bash tools/dist/changelog.sh preview          # read the section first
bash tools/dist/changelog.sh release X.Y.0    # write it as `## [X.Y.0] - <today>`, git rm the files
```

`## [Unreleased]` stays as it is: it holds no entries, only the paragraph pointing at the folder.

**Read the section against the range** before committing it, while that is still
`git log --merges v<previous>..HEAD` rather than something to reconstruct after the tag exists. A
merged pull request that changed what the machine does and left no file is an entry to write now,
in `CHANGELOG.md` directly. An entry names what somebody with the machine gets, in one sentence,
consequence first. A crate, a route, a thread, a build flag or a format's internals is the shape to
catch. It names what changed rather than what the change gives.

**The script refuses an empty folder**, because a release is not cut without a section. A release
with no predecessor is the one case that skips the range: where no `v<previous>` resolves, write the
entries as files from the branch's own commits and from what the machine does, then gather them the
same way.

## 2. Write the download page's body

[`tools/dist/release-notes.md`](tools/dist/release-notes.md) — its `## What changed` list is this
release's few highlights, taken from the section just written. A release with no predecessor heads
that list `## What it does` instead, and says what the machine is. A page whose reader cannot reach
the version before it has nothing to state a difference against. The tracked file names no
version; the run substitutes one. Its register is
[`What a release page says, and to whom`](docs/decisions/distribution.md#what-a-release-page-says-and-to-whom).

**Edit the file, never the GitHub form.** `check-no-local-refs.sh` does not read a body typed at the
point of upload, because it chooses what to read through `git ls-files`.

## 3. Raise the number

The two manifests, then both lockfiles, then the places written by hand that no script checks:
[`Bumping the version`](BUILDING.md#bumping-the-version) has the commands and the table.

`git grep -F <old version>` afterwards is the check that exists. The changelog's headings are hits it
is meant to find and leave alone. They record a release that happened, rather than a number that
advances. A release with no predecessor has no such heading yet, so every hit it reports is one to
move.

## 4. Prove the tree

**CI runs clippy and the tests, so a release does not run `task check` here.** Look at the newest CI run
on `master` first: it tested the code that this release holds, and a failure there stops the release.
The release's own pull request builds nothing, because it changes only version numbers and prose. CI
runs everything again on the tag in step 6, and a failure there stops the release too. While CI is
paused, nothing is tested before the tag, so run `task check` here.

The checks that compile nothing always run before the push:

```sh
task lint:local lint:pin lint:version lint:sdl lint:modes lint:mdns lint:cargo lint:labels lint:ci lint:changelog fmt:check
```

CI does not fetch the instrument bank, so this runs here:

```sh
task release:bank
```

**This fetches the recommended instrument bank the way a fresh install does**, and checks it against
the digests in the bank table. It downloads a few hundred megabytes. A failure stops the release
too: correct the row in
[`soundfont-banks.conf`](tools/setup/soundfont-banks.conf), or move the
recommendation. See
[`The recommended bank is fetched before a release is tagged`](docs/decisions/distribution.md#the-recommended-bank-is-fetched-before-a-release-is-tagged).

## 5. Commit, merge, and tag

One commit carrying the bump, the changelog and the notes, on a branch of its own. `master` takes
pull requests only, so the release reaches it the way every other change does:

```sh
git checkout -b release-X.Y.0
git commit -m "chore(release): X.Y.0, <short phrase naming the release>"
git push -u origin release-X.Y.0
gh pr create --fill
gh pr merge --merge --delete-branch   # once `CI ok` has passed
```

**The tag goes on the merge commit, after the merge.** That commit is the one on `master`, so it is
what the tag names and what the release is built from:

```sh
git checkout master
git pull --ff-only
git tag -a vX.Y.0 -m "karaokemachine X.Y.0"
git push origin vX.Y.0
```

**Pushing the tag starts the release build**, so it is pushed last and alone. Annotated, never
lightweight. A published tag is never moved or deleted; a mistake is the next patch version.

## 6. Stage the carriers, and upload

**The pushed tag does this.** `.github/workflows/release.yml` builds Windows, macOS, Linux, Android,
Meta Quest and iOS from the tag, checks each carrier, and fills the draft. It also runs the whole of
`ci.yml` on the tag, and fills no draft unless that passes. Watch it with
`gh run watch`. A job that failed on something outside the tree is re-run with
`gh workflow run release.yml -f tag=vX.Y.0`.

**The macOS job builds only when its signing secrets are set.** [`Releases`](BUILDING.md#releases)
lists them. Without them it warns, and the draft names the two macOS packages for step 7 to add.

## 7. Add the macOS packages on a Mac, when CI did not

Skip this step when the `macos` job built the packages. Otherwise, once the draft exists, on a Mac:

```sh
git fetch --tags && git checkout vX.Y.0
task release:macos
```

That is three commands, which are the same step without `task`:

```sh
tools/platform/macos/installer.sh --notarize
tools/platform/macos/installer-remote.sh --notarize
bash tools/dist/release.sh --add --platforms macos
```

It first checks that the checkout is at the tag with no changed tracked file, so the packages are
built from what the tag names. `--add` uploads the two notarized packages to the draft and leaves
its text alone. It replaces a package of the same name, so a Mac can also rebuild one that CI
uploaded.

**The Mac can start as soon as the tag is pushed.** Its builds take about ten minutes and CI's about
forty, so the draft is usually not there yet when they finish. The run then uploads nothing and
prints the command that uploads what it built, `bash tools/dist/release.sh --add --platforms macos`. Run
that once the draft exists; it does not build again. See
[`CI builds every release carrier, and a Mac can add the macOS packages`](docs/decisions/distribution.md#ci-builds-every-release-carrier-and-a-mac-can-add-the-macos-packages).

## By hand, from a desk

Steps 6 and 7 without CI are:

```sh
bash tools/dist/release.sh           # gather what is staged into dist/release/<version>/
bash tools/dist/release.sh --upload  # ...and fill the draft release
```

**It gathers and never builds**, so every carrier has to be staged first.
[`Releases`](BUILDING.md#releases) lists the script behind each one, and `release.sh` names any that
is missing and stops.

**Name the platforms where a Mac is not to hand.** `--platforms windows,linux,android,quest` carries those.
It leaves the two `.pkg` files, the two `.ipa` files and the four arm64 carriers out of the count
and off the page. It does that rather than failing on eight carriers the machine cannot build. Everything else holds: a named
platform whose carrier is missing still stops the run. See
[`A release page carries the platforms the machine cutting it can build`](docs/decisions/distribution.md#a-release-page-carries-the-platforms-the-machine-cutting-it-can-build).

## 8. Publish

Either way, the result is a **draft**. Somebody opens the page, sees all twenty files on it, reads
it, and only then types this:

```sh
gh release edit vX.Y.0 --draft=false
```
