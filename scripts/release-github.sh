#!/bin/sh
# Publishes a GitHub release the app's updater can find: builds the bundle, zips it, creates the release.
# Usage: scripts/release-github.sh [notes.md]   (version = crates/phosphor/Cargo.toml; needs `gh auth login`)
set -e
cd "$(dirname "$0")/.."
VER=$(grep -m1 '^version' crates/phosphor/Cargo.toml | sed 's/.*"\(.*\)"/\1/')
TAG="v$VER"
if gh release view "$TAG" -R gworkshopapps/phosphor >/dev/null 2>&1; then
  echo "Release $TAG already exists. Bump the version in crates/phosphor/Cargo.toml first."; exit 1
fi
# The downloads must be exactly the tagged source: no uncommitted code (the Mac app is built from this folder).
if ! git diff --quiet HEAD -- crates scripts Cargo.toml Cargo.lock assets || [ -n "$(git ls-files --others --exclude-standard crates scripts)" ]; then
  echo "Uncommitted code changes: commit them (and let the Windows build run) before releasing."; exit 1
fi
scripts/release-notes.sh "$VER" >/dev/null || { echo "Add a '## $VER (date)' section to CHANGELOG.md first."; exit 1; }
# Every build of this code must have passed before anything is built, tagged or published: Windows, Linux and the
# Intel Mac. Builds still running
# are waited for (up to two hours); a failed one stops the release. ALLOW_FAILED_BUILDS=1 skips this.
if [ "${ALLOW_FAILED_BUILDS:-}" != 1 ]; then
  # (Not GitHub's Windows build when our own PC makes it, see `_local/windows-build` below: it is the slowest.)
  WAIT_FOR="windows.yml linux.yml mac-intel.yml"
  [ -x _local/windows-build ] && [ -z "${WINDOWS_FROM_CI:-}" ] && WAIT_FOR="linux.yml mac-intel.yml"
  for w in $WAIT_FOR; do
    waited=0
    until [ -n "$(bash scripts/ci-run.sh "$w" --success)" ]; do
      RUN=$(bash scripts/ci-run.sh "$w" || true)  # (a network hiccup: look again next minute, not end silently)
      STATE=""
      [ -n "$RUN" ] && STATE=$(gh run view "$RUN" -R gworkshopapps/phosphor --json status,conclusion --jq '.status + " " + .conclusion' 2>/dev/null || true)
      case "$STATE" in
        # (It finished well between the two looks: the next turn of the loop sees it.)
        "completed success") continue ;;
        "completed "*) echo "The $w build of this code failed (run $RUN): fix it, push, then release again." >&2; exit 1 ;;
      esac
      if [ "$waited" -ge 120 ]; then echo "The $w build of this code hasn't finished after two hours${RUN:+ (run $RUN)}." >&2; exit 1; fi
      [ "$waited" = 0 ] && echo "Waiting for the $w build${RUN:+ (run $RUN)}…"
      waited=$((waited + 1))
      sleep 60
    done
    echo "$w: passed"
  done
fi
# Another Mac for the checks that open Phosphor's window (panels, freeze), so a release doesn't take the screen of
# the Mac somebody is working at: FREEZE_HOST, or the one line of _local/freeze-host (a file kept out of the
# repository). It needs Accessibility switched on for remote login. Not reachable: the checks run here.
FREEZE_HOST="${FREEZE_HOST:-$(cat _local/freeze-host 2>/dev/null || true)}"
if [[ -n "$FREEZE_HOST" ]] && ssh -o BatchMode=yes -o ConnectTimeout=8 "$FREEZE_HOST" true 2>/dev/null; then
  export SKIP_PANEL_CHECK=1
else
  FREEZE_HOST=""
fi
# With the Developer ID certificate: notarized zip + installer disk image (scripts/notarize-mac.sh). Without it: an
# unnotarized zip only (people then need right-click › Open the first time).
DMG=""
if security find-identity -v -p codesigning | grep -q 'Developer ID Application'; then
  bash scripts/notarize-mac.sh
  DMG=dist/Phosphor-$VER-macOS.dmg
else
  echo "No Developer ID certificate: the Mac download won't be notarized." >&2
  # Don't swap /Applications/Phosphor.app under a Phosphor that's running from it.
  if pgrep -f "/Applications/Phosphor.app/Contents/MacOS" >/dev/null 2>&1; then
    scripts/bundle-mac.sh --no-install
  else
    scripts/bundle-mac.sh
  fi
  scripts/zip-app.sh dist Phosphor.app Phosphor-mac.zip
fi
# Only /Applications/Phosphor.app should be openable: the build copy goes (Spotlight / Launchpad could open it).
/System/Library/Frameworks/CoreServices.framework/Frameworks/LaunchServices.framework/Support/lsregister -u "$PWD/dist/Phosphor.app" 2>/dev/null || true
rm -rf dist/Phosphor.app
NOTES=${1:-}
if [ -z "$NOTES" ]; then
  # This version's CHANGELOG.md section plus install steps (add the section before releasing).
  NOTES=$(mktemp)
  scripts/release-notes.sh "$VER" > "$NOTES"
fi
git tag -f "$TAG"
git push -f origin "$TAG"
ASSETS="dist/Phosphor-mac.zip${DMG:+ $DMG}"
# The Windows build of the newest code commit (docs-only commits don't build; see paths-ignore in windows.yml).
# (This Mac stays awake until the run ends: it once slept in the middle of the uploads, 40 minutes lost.)
caffeinate -i -m -s -w $$ >/dev/null 2>&1 &
CODE_SHA=$(git log -1 --format=%H -- . ':(exclude)docs' ':(exclude)*.md')
# Built on a PC of our own when `_local/windows-build <commit> <folder>` is there (a script kept out of the
# repository; about 15 minutes against GitHub's 45): the same steps as windows.yml, the zip and the installer.
WIN_RUN=""
WIN_LOCAL=""
if [ -x _local/windows-build ] && [ -z "${WINDOWS_FROM_CI:-}" ]; then
  rm -rf dist/win && mkdir -p dist/win
  if _local/windows-build "$CODE_SHA" dist/win; then
    WIN_LOCAL=1
    ASSETS="$ASSETS dist/win/Phosphor-windows.zip dist/win/Phosphor-windows-setup.exe"
    echo "Adding the Windows build made on our own PC"
  else
    echo "The Windows build on our own PC failed: taking GitHub's instead." >&2
  fi
fi
[ -n "$WIN_LOCAL" ] || WIN_RUN=$(bash scripts/windows-run.sh --success || true)
if [ -z "$WIN_LOCAL" ] && [ -z "$WIN_RUN" ] && [ "${ALLOW_NO_WINDOWS:-}" != 1 ]; then
  ANY=$(bash scripts/windows-run.sh || true)
  if [ -n "$ANY" ]; then
    echo "The Windows build of this code (run $ANY) hasn't finished successfully yet: wait for it, then release again (ALLOW_NO_WINDOWS=1 to publish Mac only)." >&2
  else
    echo "No Windows build for this code: push and let CI run, then release again (ALLOW_NO_WINDOWS=1 to publish Mac only)." >&2
  fi
  exit 1
fi
if [ -n "$WIN_RUN" ]; then
  rm -rf dist/win && mkdir -p dist/win
  if gh run download "$WIN_RUN" -R gworkshopapps/phosphor -n Phosphor-windows -D dist/win; then
    ASSETS="$ASSETS dist/win/Phosphor-windows.zip"
    # The installer, when this run made one (runs from before it existed only have the zip).
    if gh run download "$WIN_RUN" -R gworkshopapps/phosphor -n Phosphor-windows-setup -D dist/win 2>/dev/null; then
      ASSETS="$ASSETS dist/win/Phosphor-windows-setup.exe"
    fi
    echo "Adding the Windows build from run $WIN_RUN"
  fi
fi
# The Linux ARM (Raspberry Pi) package, when its build of this code succeeded (optional: never holds a release up).
LINUX_RUN=$(bash scripts/ci-run.sh linux.yml --success || true)
rm -rf dist/linux
if [ -n "$LINUX_RUN" ] && gh run download "$LINUX_RUN" -R gworkshopapps/phosphor -n Phosphor-linux-arm64 -D dist/linux 2>/dev/null; then
  ASSETS="$ASSETS dist/linux/Phosphor-linux-arm64.tar.gz"
  echo "Adding the Linux ARM build from run $LINUX_RUN"
fi
# The build for older Intel Macs (macOS 10.15+), when its build of this code succeeded (optional, like Linux).
INTEL_RUN=$(bash scripts/ci-run.sh mac-intel.yml --success || true)
rm -rf dist/intel
if [ -n "$INTEL_RUN" ] && gh run download "$INTEL_RUN" -R gworkshopapps/phosphor -n Phosphor-mac-intel -D dist/intel 2>/dev/null; then
  # GitHub signs it ad-hoc: sign and notarize it here so it opens without a warning, like the Apple Silicon one.
  if security find-identity -v -p codesigning | grep -q 'Developer ID Application'; then
    bash scripts/notarize-app-zip.sh dist/intel/Phosphor-mac-intel.zip
  fi
  ASSETS="$ASSETS dist/intel/Phosphor-mac-intel.zip"
  echo "Adding the Intel Mac build from run $INTEL_RUN"
fi
# The Mac app must still answer after a file window closes, and Quit must end it (owner, 2026-12-02: "always check
# that the software does not freeze when a new update comes out"). Real keys: needs the screen unlocked.
# SKIP_FREEZE_CHECK=1 only when the owner says so.
if [[ -z "${SKIP_FREEZE_CHECK:-}" ]]; then
  if [[ -n "$FREEZE_HOST" ]]; then
    # (The app as people get it: unpacked from the download.)
    FREEZE="/tmp/phosphor-freeze-$$"
    ssh -o BatchMode=yes "$FREEZE_HOST" "rm -rf $FREEZE && mkdir -p $FREEZE"
    scp -q -o BatchMode=yes dist/Phosphor-mac.zip scripts/freeze-check.sh scripts/panel-check.sh scripts/slow-quit-check.sh scripts/click-sweep.sh "$FREEZE_HOST:$FREEZE/"
    # Twice: the freeze needs macOS to miss a redraw, which it doesn't do on every run.
    # Then the click sweep (scripts/click-sweep.sh): every menu opened and its fields clicked, and a real mouse click
    # on every button of every panel, in a window and in full screen (owner, 2026-12-10: "test ALL button clicks").
    # SKIP_CLICK_SWEEP=1 leaves the click sweep out (a fix that has to go out fast, its own change tested by hand on
    # both platforms): only when the owner says so. The panel, freeze and slow-quit checks always run.
    SWEEPS=" && sh click-sweep.sh $FREEZE/Phosphor.app/Contents/MacOS/Phosphor menus && sh click-sweep.sh $FREEZE/Phosphor.app/Contents/MacOS/Phosphor window && sh click-sweep.sh $FREEZE/Phosphor.app/Contents/MacOS/Phosphor full"
    if [[ -n "${SKIP_CLICK_SWEEP:-}" ]]; then
      SWEEPS=""
      echo "CLICK_SWEEP skipped (SKIP_CLICK_SWEEP): the owner's word, this release only"
    fi
    if ! ssh -o BatchMode=yes "$FREEZE_HOST" "cd $FREEZE && ditto -xk Phosphor-mac.zip . && sh panel-check.sh Phosphor.app/Contents/MacOS/Phosphor && sh freeze-check.sh Phosphor.app/Contents/MacOS/Phosphor && sh freeze-check.sh Phosphor.app/Contents/MacOS/Phosphor && sh slow-quit-check.sh $FREEZE/Phosphor.app/Contents/MacOS/Phosphor$SWEEPS"; then
      ssh -o BatchMode=yes "$FREEZE_HOST" "rm -rf $FREEZE" || true
      echo "The panel, freeze or click check didn't pass on the other Mac: nothing published." >&2
      exit 1
    fi
    ssh -o BatchMode=yes "$FREEZE_HOST" "rm -rf $FREEZE" || true
  else
    # (The app as people get it: unpacked from the download; dist/Phosphor.app is gone once the disk image is made.)
    FREEZE=$(mktemp -d)
    ditto -xk dist/Phosphor-mac.zip "$FREEZE"
    if ! sh scripts/freeze-check.sh "$FREEZE/Phosphor.app/Contents/MacOS/Phosphor"; then
      rm -rf "$FREEZE"
      echo "The freeze check didn't pass (scripts/freeze-check.sh): nothing published." >&2
      exit 1
    fi
    rm -rf "$FREEZE"
  fi
fi
# The Windows installer goes out with the version in its name (Phosphor-0.5.55-Windows-setup.exe), like the Mac
# disk image; the builds make it as Phosphor-windows-setup.exe.
if [ -f dist/win/Phosphor-windows-setup.exe ]; then
  mv -f dist/win/Phosphor-windows-setup.exe "dist/win/Phosphor-$VER-Windows-setup.exe"
  ASSETS=$(echo "$ASSETS" | sed "s|dist/win/Phosphor-windows-setup.exe|dist/win/Phosphor-$VER-Windows-setup.exe|")
fi
# Unpack every download the ways people's computers do and check it opens (signature, Gatekeeper, libraries).
CHECK=$(mktemp -d)
for a in $ASSETS; do cp "$a" "$CHECK/"; done
# SHA256SUMS: every download's checksum, in the form `shasum -a 256 -c SHA256SUMS` reads (made last: nothing
# changes a download after this).
(cd "$CHECK" && shasum -a 256 * > "$OLDPWD/dist/SHA256SUMS")
ASSETS="$ASSETS dist/SHA256SUMS"
cp dist/SHA256SUMS "$CHECK/"
if ! bash scripts/check-downloads.sh "$CHECK"; then
  rm -rf "$CHECK"
  echo "The downloads didn't pass scripts/check-downloads.sh: nothing published." >&2
  exit 1
fi
rm -rf "$CHECK"
# A draft first, each download sent on its own with retries (one upload timing out once lost a whole checked
# release run), public only when every file is there.
gh release create "$TAG" -R gworkshopapps/phosphor --draft --title "Phosphor VJ $VER" --notes-file "$NOTES"
for a in $ASSETS; do
  sent=0
  for try in 1 2 3 4 5; do
    if gh release upload "$TAG" "$a" -R gworkshopapps/phosphor --clobber; then sent=1; break; fi
    echo "Sending $a again ($try)." >&2
    sleep 10
  done
  if [ "$sent" != 1 ]; then
    echo "Couldn't send $a: the release is still a draft, nothing published." >&2
    exit 1
  fi
done
gh release edit "$TAG" -R gworkshopapps/phosphor --draft=false --latest
echo "Published $TAG. Running apps install it within the hour, and when they next open."
