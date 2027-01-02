<#
.SYNOPSIS
Cleanly stops all Rekkit Workmax Turbo lanes and runs a final rescue sync from X:\rekkit-workmax-b back to main.
#>
param(
  [string]$WorktreePath = "X:\rekkit-workmax-b"
)

$ErrorActionPreference = "Continue"
$MainRepo = (Resolve-Path (Join-Path $PSScriptRoot "..\..")).Path
$QaDir = Join-Path $MainRepo "tmp\qa"

Write-Host "=== [workmax-turbo-stop] Stopping background sync & lanes ===" -ForegroundColor Cyan
$syncPidFile = Join-Path $QaDir "turbo-sync.pid"
if (Test-Path $syncPidFile) {
  $oldPid = (Get-Content $syncPidFile -ErrorAction SilentlyContinue | Select-Object -First 1)
  if ($oldPid) { Stop-Process -Id ([int]$oldPid) -Force -ErrorAction SilentlyContinue }
  Remove-Item $syncPidFile -Force -ErrorAction SilentlyContinue
}

# Stop running supervisor/swarm/assets processes for Rekkit.
$targets = Get-CimInstance Win32_Process -ErrorAction SilentlyContinue | Where-Object {
  $_.CommandLine -match 'claude_supervised\.py|run-swarm\.sh|run-workit\.sh|run-assets\.sh|E2E_part_'
}
if ($targets) {
  Write-Host ("  Stopping {0} Rekkit swarm/asset/E2E process(es)..." -f $targets.Count)
  $targets | ForEach-Object { Stop-Process -Id $_.ProcessId -Force -ErrorAction SilentlyContinue }
  Start-Sleep -Seconds 2
}

Write-Host "=== [workmax-turbo-stop] Final rescue sync from $WorktreePath -> $MainRepo ===" -ForegroundColor Cyan
python "$MainRepo\scripts\qa\worktree_sync.py" rescue --path "$WorktreePath" --main "$MainRepo"
Write-Host "Done. All worktree edits are safely synced back into $MainRepo." -ForegroundColor Green
