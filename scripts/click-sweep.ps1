# The click sweep on Windows: real mouse clicks on every button of every panel, and a list of the ones whose click
# didn't arrive (crates/phosphor/src/app/click_probe.rs). The clicks do nothing in the program.
# Usage: powershell -File click-sweep.ps1 -Exe C:\path\Phosphor.exe -Out C:\path\sweep [-Maximized]
# Run it in the signed-in desktop session (a scheduled task with /IT): it moves the real mouse.
param([string]$Exe, [string]$Out, [switch]$Maximized, [string]$Mode = 'clicks', [string]$Tabs = '')
Add-Type @"
using System; using System.Runtime.InteropServices;
public class Mouse {
  [DllImport("user32.dll")] public static extern bool SetProcessDPIAware();
  [DllImport("user32.dll")] public static extern bool SetCursorPos(int x, int y);
  [DllImport("user32.dll")] public static extern void mouse_event(uint f, uint dx, uint dy, uint d, UIntPtr e);
  [DllImport("user32.dll")] public static extern bool ShowWindow(IntPtr h, int n);
  [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr h);
}
"@
[Mouse]::SetProcessDPIAware() | Out-Null
Remove-Item -Recurse -Force $Out -ErrorAction SilentlyContinue
New-Item -ItemType Directory -Force $Out | Out-Null
$env:PHOSPHOR_BENCH_PROBE = $Out; $env:PHOSPHOR_BENCH_PROBE_MODE = $Mode; if ($Tabs) { $env:PHOSPHOR_BENCH_PROBE_TABS = $Tabs } $env:PHOSPHOR_NO_UPDATE_CHECK = '1'; $env:PHOSPHOR_PROFILE = 'clicksweep'
$p = Start-Process $Exe -ArgumentList '--bench 2' -PassThru -RedirectStandardOutput "$Out\out.log" -RedirectStandardError "$Out\err.log"
# (Its window takes a moment to exist.)
$null = $p.Handle
$h = [IntPtr]::Zero
for ($i = 0; $i -lt 40 -and $h -eq [IntPtr]::Zero; $i++) { Start-Sleep -Milliseconds 250; $h = (Get-Process -Id $p.Id -ErrorAction SilentlyContinue).MainWindowHandle }
Start-Sleep -Seconds 1
if ($Maximized) { [Mouse]::ShowWindow($h, 3) | Out-Null }
[Mouse]::SetForegroundWindow($h) | Out-Null
$n = 1
while (-not (Test-Path "$Out\done") -and -not $p.HasExited) {
  $line = $null
  if (Test-Path "$Out\next-$n") { try { $line = Get-Content "$Out\next-$n" -ErrorAction Stop | Select-Object -First 1 } catch {} }
  $f = if ($line) { $line.Trim().Split(' ') } else { @() }
  if ($f.Count -eq 3) {
    [Mouse]::SetCursorPos([int]$f[1], [int]$f[2]) | Out-Null
    if ($f[0] -eq 'click') {
      # (Held a moment, as a hand does.)
      Start-Sleep -Milliseconds 30
      [Mouse]::mouse_event(2, 0, 0, 0, [UIntPtr]::Zero); Start-Sleep -Milliseconds 80; [Mouse]::mouse_event(4, 0, 0, 0, [UIntPtr]::Zero)
    }
    Remove-Item "$Out\next-$n" -ErrorAction SilentlyContinue
    New-Item -ItemType File -Force "$Out\ack-$n" | Out-Null
    $n++
  } else { Start-Sleep -Milliseconds 15 }
}
if (-not $p.WaitForExit(30000)) { $p.Kill() }
"SWEEP END" | Add-Content "$Out\report.txt"
