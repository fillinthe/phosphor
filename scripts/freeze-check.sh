#!/bin/sh
# Does Phosphor still answer after a file window closes, and does Quit end it? (Mac)
#
#   scripts/freeze-check.sh [path/to/phosphor]      default: dist/Phosphor.app's program
#
# Runs the program in its own profile, opens File > Open by key, closes the file window with a real Escape, then
# presses a real Cmd+O (it must open again: the app takes input), closes that one, and presses a real Cmd+Q (the
# program must end). Real keys go through System Events, so the terminal needs Accessibility permission, and keys are
# only sent while Phosphor is the front app. Prints FREEZE_CHECK ok, or FREEZE_CHECK FAILED and why (exit 1);
# FREEZE_CHECK not run (exit 2) when it can't press keys.
#
# Why: 0.5.20 to 0.5.34 stopped taking clicks and keys after a file window closed while still drawing, and Quit
# could leave the program running with no window (2026-12-02). Every release runs this.

BIN="${1:-dist/Phosphor.app/Contents/MacOS/phosphor}"
[ -x "$BIN" ] || { echo "FREEZE_CHECK not run: no program at $BIN"; exit 2; }
[ "$(uname)" = "Darwin" ] || { echo "FREEZE_CHECK not run: Mac only"; exit 2; }

LOG="$(mktemp -t phosphor-freeze-check)"
PROFILE="freezecheck$$"
# (No update check: an older copy under test would replace itself with the newest release and pass as that one.)
PHOSPHOR_NO_UPDATE_CHECK=1 PHOSPHOR_PROFILE="$PROFILE" "$BIN" --bench 90 --keys "cmd+o@6" >"$LOG" 2>&1 &
PID=$!
# (No "Terminated" line from the shell when the check ends the program itself.)
disown 2>/dev/null || true

finish() {
    kill "$PID" 2>/dev/null
    rm -rf "$HOME/Library/Application Support/Phosphor-Profile-$PROFILE"
    rm -f "$LOG"
}
ask() { osascript -e "tell application \"System Events\" to tell (first process whose unix id is $PID) to $1" 2>/dev/null; }
# A key for Phosphor, only while it's in front (never typed into whatever else is).
press() {
    [ "$(ask 'get frontmost')" = "true" ] || ask 'set frontmost to true' >/dev/null
    sleep 0.5
    [ "$(ask 'get frontmost')" = "true" ] || return 1
    osascript -e "tell application \"System Events\" to $1" 2>/dev/null
}
opens() { grep -c "menu: Open" "$LOG"; }
fail() { echo "FREEZE_CHECK FAILED: $1"; grep -E "redraw didn't come|took [0-9]+ ms|panicked" "$LOG" | tail -5; finish; exit 1; }

sleep 12
kill -0 "$PID" 2>/dev/null || fail "the program ended by itself in its first 12 s"
[ "$(opens)" = "1" ] || fail "File > Open by key did not run (opened $(opens) times)"
press 'key code 53' || { echo "FREEZE_CHECK not run: can't bring Phosphor to the front or press keys (Accessibility permission?)"; finish; exit 2; }
sleep 4
press 'keystroke "o" using command down' || fail "Phosphor could not be brought to the front after the file window closed"
sleep 4
[ "$(opens)" = "2" ] || fail "no answer to Cmd+O after the file window closed (frozen: draws, takes no keys)"
press 'key code 53'
sleep 3
press 'keystroke "q" using command down'
n=0
while kill -0 "$PID" 2>/dev/null; do
    n=$((n + 1))
    [ "$n" -gt 16 ] && fail "Quit did not end the program in 8 s"
    sleep 0.5
done
echo "FREEZE_CHECK ok (answers after a file window closes; Quit ends it)"
finish
exit 0
