#!/usr/bin/env bash
#
# The signing keychain of a macOS job in .github/workflows/release.yml. Not meant for a desk, where
# the login keychain already holds both identities.
#
#   bash tools/platform/macos/ci-keychain.sh create            # both identities, for staging
#   bash tools/platform/macos/ci-keychain.sh create --notary   # ...and the notarytool profile
#   bash tools/platform/macos/ci-keychain.sh delete            # the keychain and the .p12, always
#
# **One script because five jobs make this keychain.** Each part of `macos-build` signs what it
# stages, and the `macos` job signs the package and notarizes it. Five inline copies of a dozen
# `security` lines would drift, and a keychain missing its partition list fails as a codesign dialog
# nobody can click.
#
# **It names the identity in `$GITHUB_ENV`, because staging signs only when it is set.**
# `pkg_resolve_signing` sets `KM_SIGN_IDENTITY` for `installer.sh --notarize`, but a part that runs
# `tools/platform/macos/app-bundle.sh` or `tools/dist/cmd.sh` has no such step, and without it the
# programs are signed ad hoc and notarization refuses the package. The identity comes from pkg.sh, so
# its name stays in one file.
#
# Reads `KM_MACOS_CERTIFICATES_P12_B64` and `KM_MACOS_CERTIFICATES_PASSWORD`: one base64 `.p12`
# holding the Developer ID Application and the Developer ID Installer. `--notary` also reads
# `KM_NOTARY_APPLE_ID`, `KM_NOTARY_PASSWORD` and `KM_APPLE_TEAM_ID`, and stores the profile under the
# name pkg.sh defaults to. The keychain password protects a file deleted when the job ends, so a
# random one serves.

set -euo pipefail

cd "$(dirname "$0")/../../.."

. tools/dist/common.sh
. tools/platform/macos/pkg.sh

: "${RUNNER_TEMP:?ci-keychain: RUNNER_TEMP is not set; this runs in a GitHub Actions job}"
: "${GITHUB_ENV:?ci-keychain: GITHUB_ENV is not set; this runs in a GitHub Actions job}"

KEYCHAIN="$RUNNER_TEMP/signing.keychain-db"
P12="$RUNNER_TEMP/signing.p12"

case "${1:-}" in
  create)
    notary=0
    case "${2:-}" in
      --notary) notary=1 ;;
      "") ;;
      *) echo "ci-keychain: unknown option $2" >&2; exit 2 ;;
    esac
    password="$(openssl rand -hex 24)"
    printf '%s' "$KM_MACOS_CERTIFICATES_P12_B64" | base64 -d > "$P12"
    security create-keychain -p "$password" "$KEYCHAIN"
    security set-keychain-settings -lut 21600 "$KEYCHAIN"
    security unlock-keychain -p "$password" "$KEYCHAIN"
    security import "$P12" -k "$KEYCHAIN" -f pkcs12 -A -P "$KM_MACOS_CERTIFICATES_PASSWORD"
    rm -f "$P12"
    # The partition list lets codesign and productbuild use the keys without a dialog.
    security set-key-partition-list -S apple-tool:,apple:,codesign: -s -k "$password" "$KEYCHAIN" > /dev/null
    # shellcheck disable=SC2046  # one word per keychain already on the search list
    security list-keychains -d user -s "$KEYCHAIN" $(security list-keychains -d user | tr -d '"')
    if [ "$notary" -eq 1 ]; then
      xcrun notarytool store-credentials "$KM_NOTARIZE_PROFILE" --keychain "$KEYCHAIN" \
        --apple-id "$KM_NOTARY_APPLE_ID" --team-id "$KM_APPLE_TEAM_ID" --password "$KM_NOTARY_PASSWORD"
    fi
    {
      echo "KM_NOTARY_KEYCHAIN=$KEYCHAIN"
      echo "KM_SIGN_IDENTITY=$KM_NOTARIZE_APPLICATION"
    } >> "$GITHUB_ENV"
    ;;
  delete)
    rm -f "$P12"
    if [ -e "$KEYCHAIN" ]; then
      security delete-keychain "$KEYCHAIN" || true
    fi
    ;;
  *)
    echo "usage: tools/platform/macos/ci-keychain.sh create [--notary] | delete" >&2
    exit 2
    ;;
esac
