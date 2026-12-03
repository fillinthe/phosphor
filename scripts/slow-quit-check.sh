#!/bin/sh
# Is a Phosphor that's busy left alone until its work is done? (Mac)
#
#   scripts/slow-quit-check.sh [path/to/phosphor]      default: dist/Phosphor.app's program
#
# Starts the program in its own profile with a Quit that takes 45 s (PHOSPHOR_TEST_SLOW_QUIT, standing in for a
# save or a recording being finished), picks Quit in its menu, and checks that the watchdog (which ends a Phosphor
# that draws nothing for 20 s) leaves it alone: still running 35 s later, gone by itself afterwards, no "froze" line,
# not opened again. Prints SLOW_QUIT ok, or SLOW_QUIT FAILED and why (exit 1); not run = exit 2.
# With PHOSPHOR_TEST_NOT_BUSY=1 the program doesn't say it's busy: the check must then FAIL (that's the proof it tests
# something). Run it on a test Mac: it ends every Phosphor started from the same path.
#
# Why: only the person quitting ends Phosphor, however busy it is (owner, 2026-12-03).

BIN="${1:-dist/Phosphor.app/Contents/MacOS/phosphor}"
[ -x "$BIN" ] || { echo "SLOW_QUIT not run: no program at $BIN"; exit 2; }
[ "$(uname)" = "Darwin" ] || { echo "SLOW_QUIT not run: Mac only"; exit 2; }

PROFILE="slowquit$$"
FOLDER="$HOME/Library/Application Support/Phosphor-Profile-$PROFILE"
PHOSPHOR_NO_UPDATE_CHECK=1 PHOSPHOR_PROFILE="$PROFILE" PHOSPHOR_TEST_SLOW_QUIT=45 "$BIN" >/dev/null 2>&1 &
PID=$!
disown 2>/dev/null || true

finish() {
    kill "$PID" 2>/dev/null
    sleep 1
    # (The watchdog of a failed run opens Phosphor again: that copy goes too.)
    pkill -f "$BIN" 2>/dev/null
    rm -rf "$FOLDER"
}
fail() { echo "SLOW_QUIT FAILED: $1"; tail -3 "$FOLDER/crash.log" 2>/dev/null; finish; exit 1; }
ask() { osascript -e "tell application \"System Events\" to tell (first process whose unix id is $PID) to $1" 2>/dev/null; }

sleep 12
kill -0 "$PID" 2>/dev/null || fail "the program ended by itself in its first 12 s"
asked=0
for _ in 1 2 3; do
    ask 'click (first menu item of menu 1 of menu bar item 2 of menu bar 1 whose name starts with "Quit ")' >/dev/null && { asked=1; break; }
    sleep 2
done
[ "$asked" = "1" ] || { echo "SLOW_QUIT not run: can't pick Quit in the menu (Accessibility permission)"; finish; exit 2; }
# The watchdog ends a frozen Phosphor after 20 s: at 35 s a busy one must still be there.
sleep 35
kill -0 "$PID" 2>/dev/null || fail "ended while it was still busy quitting (35 s into a 45 s Quit)"
n=0
while kill -0 "$PID" 2>/dev/null; do
    n=$((n + 1))
    [ "$n" -gt 60 ] && fail "still running 30 s after its Quit should have finished"
    sleep 0.5
done
grep -q "froze" "$FOLDER/crash.log" 2>/dev/null && fail "the watchdog called it frozen"
sleep 3
pgrep -f "$BIN" >/dev/null && fail "Phosphor was opened again after quitting"
echo "SLOW_QUIT ok (a 45 s Quit was left to finish; nothing ended or reopened it)"
finish
exit 0
