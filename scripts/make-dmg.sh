#!/bin/bash
# The Mac installer: a disk image whose window shows Phosphor, an arrow and Applications (drag to install).
# Usage: scripts/make-dmg.sh <Phosphor.app> <out.dmg>
# The picture is macos/dmg/background.tiff (1x and 2x in one file), the GWorkshop installer look shared by its apps.
# Uses dmgbuild (MIT) from a build-only Python environment in target/ (made on first use; not part of the app).
set -euo pipefail
cd "$(dirname "$0")/.."
APP="$1"
OUT="$2"
VENV="${DMG_VENV:-target/dmg-venv}"
# (Made again when it doesn't run: a venv copied or moved from another folder keeps the old folder's path inside.)
if ! "$VENV/bin/dmgbuild" --help >/dev/null 2>&1; then
  rm -rf "$VENV"
  python3 -m venv "$VENV"
  "$VENV/bin/pip" install -q "dmgbuild==1.6.7"
fi
rm -f "$OUT"
"$VENV/bin/dmgbuild" -s scripts/dmg-settings.py -D app="$APP" -D background=macos/dmg/background.tiff "Phosphor" "$OUT" >/dev/null
echo "made $OUT"
