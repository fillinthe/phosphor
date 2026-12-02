#!/bin/sh
# Does Phosphor still answer after a file window closes, and does Quit end it? (Mac)
#
#   scripts/freeze-check.sh [path/to/phosphor]      default: dist/Phosphor.app's program
#
# Runs the program in its own profile, opens File > Open by key, closes the file window with a real Escape, then
# presses a real Cmd+O (it must open again: the app takes input), closes that one, and picks Quit in its own menu (the
# program must end). Real keys go through System Events, so the terminal needs Accessibility permission; keys are
# only sent while Phosphor is the front app, and a step another app interrupted is tried again. Prints FREEZE_CHECK ok, or FREEZE_CHECK FAILED and why (exit 1);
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
# A key for Phosphor, only while it's in front (never typed into whatever else is). The look and the key are one
# script, and it answers "true" only when Phosphor was in front before and after: on a Mac somebody is using, another
# app can take the front at any moment, and then the step is tried again instead of counted as a freeze.
press() {
    [ "$(osascript 2>/dev/null <<EOS
tell application "System Events"
    set p to first process whose unix id is $PID
    if not (frontmost of p) then
        set frontmost of p to true
        delay 0.5
    end if
    if (unix id of first process whose frontmost is true) is not $PID then return false
    $1
    delay 0.2
    return (unix id of first process whose frontmost is true) is $PID
end tell
EOS
)" = "true" ]
}
# The same, tried again while another app keeps taking the front.
press_held() {
    for _ in 1 2 3 4; do press "$1" && return 0; sleep 1; done
    return 1
}
opens() { grep -c "menu: Open" "$LOG"; }
fail() { echo "FREEZE_CHECK FAILED: $1"; grep -E "redraw didn't come|took [0-9]+ ms|panicked" "$LOG" | tail -5; finish; exit 1; }

sleep 12
kill -0 "$PID" 2>/dev/null || fail "the program ended by itself in its first 12 s"
[ "$(opens)" = "1" ] || fail "File > Open by key did not run (opened $(opens) times)"
press_held 'key code 53' || { echo "FREEZE_CHECK not run: can't keep Phosphor in front or press keys (Accessibility permission, or the Mac is in use)"; finish; exit 2; }
sleep 4
# Cmd+O must open the file window again. A press while another app took the front proves nothing: try again. One
# press that reached Phosphor decides it (more presses can wake a frozen window and hide the freeze).
held=0
for _ in 1 2 3 4; do
    press 'keystroke "o" using command down' && held=1
    sleep 4
    [ "$held" = "1" ] && break
    [ "$(opens)" -ge 2 ] && break
done
if [ "$(opens)" -lt 2 ]; then
    [ "$held" = "1" ] && fail "no answer to Cmd+O after the file window closed (frozen: draws, takes no keys)"
    echo "FREEZE_CHECK not run: another app kept taking the front (the Mac is in use)"; finish; exit 2
fi
press_held 'key code 53'
sleep 3
# Quit through Phosphor's own menu (the item Cmd+Q presses): a typed Cmd+Q could land in another app.
for _ in 1 2 3; do
    ask 'click (first menu item of menu 1 of menu bar item 2 of menu bar 1 whose name starts with "Quit ")' >/dev/null && break
    press 'key code 53'; sleep 2
done
n=0
while kill -0 "$PID" 2>/dev/null; do
    n=$((n + 1))
    [ "$n" -gt 16 ] && fail "Quit did not end the program in 8 s"
    sleep 0.5
done
echo "FREEZE_CHECK ok (answers after a file window closes; Quit ends it)"
finish
exit 0
