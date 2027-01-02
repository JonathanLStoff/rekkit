<#
.SYNOPSIS
One-command reboot-safe launcher for Rekkit Workmax Turbo (2 parallel Fable lanes + Antigravity assets + 5m auto-sync).

.DESCRIPTION
1. Cleans up orphaned E2E game processes and rescues any stranded edits from X:\rekkit-workmax-b back to main.
2. Stops rust-analyzer (VS Code LSP only; 0 impact on Claude agents) to free 8-22 GB RAM unless -KeepRustAnalyzer is set.
3. Splits the live unclaimed mod queue into disjoint Lane A (main) and Lane B (X:\rekkit-workmax-b, 0 MB on C:).
4. Launches Lane A, Lane B, a 5-minute background rescue sync loop, and optional Antigravity asset redraw sidecar.
#>
param(
  [string]$WorktreePath = "X:\rekkit-workmax-b",
  [int]$LaneACount = 3,
  [int]$LaneBCount = 3,
  [switch]$KeepRustAnalyzer,
  [switch]$NoAssets,
  [switch]$DryRun
)

$ErrorActionPreference = "Stop"
$MainRepo = (Resolve-Path (Join-Path $PSScriptRoot "..\..")).Path
$QaDir = Join-Path $MainRepo "tmp\qa"
New-Item -ItemType Directory -Force -Path $QaDir | Out-Null

# Pick drive with free space if X: is unavailable
if (-not (Test-Path (Split-Path $WorktreePath -Qualifier))) {
  foreach ($drv in @("Y:", "S:", "Z:")) {
    if (Test-Path $drv) {
      $WorktreePath = "$drv\rekkit-workmax-b"
      break
    }
  }
}

Write-Host "=== [workmax-turbo] Step 1: Crash recovery & X: worktree rescue ===" -ForegroundColor Cyan
# Kill only orphaned headless E2E harness games left behind by an earlier crash/reboot.
$orphans = Get-CimInstance Win32_Process -ErrorAction SilentlyContinue | Where-Object {
  $_.CommandLine -match 'E2E_part_|e2e-report\\part_'
}
if ($orphans) {
  Write-Host ("  Stopping {0} orphaned E2E game process(es)..." -f $orphans.Count)
  if (-not $DryRun) {
    $orphans | ForEach-Object { Stop-Process -Id $_.ProcessId -Force -ErrorAction SilentlyContinue }
  }
}

if ($DryRun) {
  Write-Host "  [DRY RUN] Would run: python scripts/qa/worktree_sync.py ensure --path $WorktreePath --main $MainRepo"
} else {
  python "$MainRepo\scripts\qa\worktree_sync.py" ensure --path "$WorktreePath" --main "$MainRepo"
  if ($LASTEXITCODE -ne 0) { throw "worktree_sync.py ensure failed (exit $LASTEXITCODE)" }
}

Write-Host "=== [workmax-turbo] Step 2: RAM check & rust-analyzer pause ===" -ForegroundColor Cyan
if (-not $KeepRustAnalyzer) {
  $ra = Get-Process -Name "rust-analyzer*" -ErrorAction SilentlyContinue
  if ($ra) {
    $gb = [math]::Round((($ra | Measure-Object PrivateMemorySize64 -Sum).Sum / 1GB), 2)
    if ($DryRun) {
      Write-Host "  [DRY RUN] Would stop $($ra.Count) rust-analyzer process(es) (~$gb GB RAM; VS Code respawns it on next Rust edit)."
    } else {
      $ra | Stop-Process -Force -ErrorAction SilentlyContinue
      Start-Sleep -Seconds 2
      Write-Host "  Stopped rust-analyzer (~$gb GB freed; 0 impact on Claude agents)."
    }
  } else {
    Write-Host "  rust-analyzer not running."
  }
}

$os = Get-CimInstance Win32_OperatingSystem
$freeGb = [math]::Round($os.FreePhysicalMemory / 1MB, 1)
if ($freeGb -ge 14.0) {
  $rekkitGames = "4"; $rekkitQuiet = "0"
} else {
  $rekkitGames = "2"; $rekkitQuiet = "1"
}
Write-Host "  Free RAM: ${freeGb} GB -> REKKIT_GAMES=$rekkitGames, REKKIT_BUILD_QUIET=$rekkitQuiet"

Write-Host "=== [workmax-turbo] Step 3: Split mod queue into disjoint lanes ===" -ForegroundColor Cyan
$splitOut = python "$MainRepo\scripts\qa\worktree_sync.py" queue-split --main "$MainRepo" --lane-a $LaneACount --lane-b $LaneBCount
$laneA = ($splitOut | Where-Object { $_ -like "LANE_A=*" }) -replace "^LANE_A=", ""
$laneB = ($splitOut | Where-Object { $_ -like "LANE_B=*" }) -replace "^LANE_B=", ""
Write-Host "  Lane A (Main: $MainRepo): $laneA"
Write-Host "  Lane B (Worktree: $WorktreePath): $laneB"
if (-not $NoAssets) {
  Write-Host "  Lane C (Sidecar): make assets-agy-inf (Antigravity/Gemini quota; 0 Claude tokens)"
}

$mainPosix = $MainRepo -replace '\\', '/'
$launchA = Join-Path $QaDir "launch-lane-a.ps1"
$launchB = Join-Path $QaDir "launch-lane-b.ps1"
$launchC = Join-Path $QaDir "launch-lane-c.ps1"

$scriptA = @"
Set-Location '$MainRepo'
`$env:REKKIT_GAMES = '$rekkitGames'
`$env:REKKIT_BUILD_QUIET = '$rekkitQuiet'
`$env:REKKIT_LANE_ID = 'lane-a'
`$env:REKKIT_SKIP_MODS = '$laneB'
make workmax MODS="$laneA" WORKMAX_MODS=$LaneACount WORKMAX_MAX_WORKERS=$LaneACount WORKMAX_MAX_LEAVES=3 WORKMAX_LEAF_EFFORT=low
"@

$scriptB = @"
Set-Location '$WorktreePath'
`$env:REKKIT_GAMES = '$rekkitGames'
`$env:REKKIT_BUILD_QUIET = '$rekkitQuiet'
`$env:REKKIT_LANE_ID = 'lane-b'
`$env:REKKIT_SKIP_MODS = '$laneA'
`$env:REKKIT_WORKTREE_SYNC_TO = '$mainPosix'
`$env:REKKIT_PREFLIGHT_DONE = '1'
`$env:REKKIT_SKIP_SETUP = '1'
`$syncJob = Start-Job -ScriptBlock {
  param(`$wt, `$main)
  while (`$true) {
    Start-Sleep -Seconds 300
    python "`$main\scripts\qa\worktree_sync.py" rescue --path `$wt --main `$main | Out-Null
  }
} -ArgumentList '$WorktreePath', '$MainRepo'
try {
  make workmax MODS="$laneB" WORKMAX_MODS=$LaneBCount WORKMAX_MAX_WORKERS=$LaneBCount WORKMAX_MAX_LEAVES=3 WORKMAX_LEAF_EFFORT=low
} finally {
  Stop-Job `$syncJob -ErrorAction SilentlyContinue
  Remove-Job `$syncJob -Force -ErrorAction SilentlyContinue
  python '$MainRepo\scripts\qa\worktree_sync.py' rescue --path '$WorktreePath' --main '$MainRepo'
}
"@

$scriptC = @"
Set-Location '$MainRepo'
make assets-agy-inf
"@

if ($DryRun) {
  Write-Host ""
  Write-Host "[DRY RUN] Ready. Per-lane launcher scripts that would run (no wt.exe semicolon splitting):" -ForegroundColor Green
  Write-Host "  Lane A ($MainRepo): MODS='$laneA' REKKIT_LANE_ID=lane-a REKKIT_SKIP_MODS='$laneB'"
  if ($laneB) { Write-Host "  Lane B ($WorktreePath): MODS='$laneB' REKKIT_LANE_ID=lane-b REKKIT_SKIP_MODS='$laneA'" }
  if (-not $NoAssets) { Write-Host "  Lane C ($MainRepo): make assets-agy-inf" }
  exit 0
}

Set-Content -Path $launchA -Value $scriptA -Encoding utf8
Set-Content -Path $launchB -Value $scriptB -Encoding utf8
Set-Content -Path $launchC -Value $scriptC -Encoding utf8

Write-Host "=== [workmax-turbo] Step 4: Start 5m auto-sync watchdog & launch lanes ===" -ForegroundColor Cyan
# Stop any prior background sync watchdog before starting a fresh one.
$syncPidFile = Join-Path $QaDir "turbo-sync.pid"
if (Test-Path $syncPidFile) {
  $oldPid = (Get-Content $syncPidFile -ErrorAction SilentlyContinue | Select-Object -First 1)
  if ($oldPid) { Stop-Process -Id ([int]$oldPid) -Force -ErrorAction SilentlyContinue }
}
$syncScript = "while (`$true) { Start-Sleep -Seconds 300; python '$MainRepo\scripts\qa\worktree_sync.py' rescue --path '$WorktreePath' --main '$MainRepo' | Out-Null }"
$syncProc = Start-Process pwsh -WindowStyle Hidden -ArgumentList @("-NoProfile", "-Command", $syncScript) -PassThru
$syncProc.Id | Set-Content -Path $syncPidFile -Encoding ascii

$wtExe = Get-Command wt.exe -ErrorAction SilentlyContinue
if ($wtExe) {
  # Use -File (zero semicolons inside args!) and space-free --title values (Start-Process joins args with spaces).
  $wtArgs = @("-w", "new", "new-tab", "--title", "Workmax-A", "-d", $MainRepo, "pwsh", "-NoExit", "-NoProfile", "-ExecutionPolicy", "Bypass", "-File", $launchA)
  if ($laneB) {
    $wtArgs += @(";", "new-tab", "--title", "Workmax-B-X", "-d", $WorktreePath, "pwsh", "-NoExit", "-NoProfile", "-ExecutionPolicy", "Bypass", "-File", $launchB)
  }
  if (-not $NoAssets) {
    $wtArgs += @(";", "new-tab", "--title", "Assets-Agy", "-d", $MainRepo, "pwsh", "-NoExit", "-NoProfile", "-ExecutionPolicy", "Bypass", "-File", $launchC)
  }
  Start-Process $wtExe.Source -ArgumentList $wtArgs
  Write-Host "Launched all lanes in one Windows Terminal window (sync watchdog PID=$($syncProc.Id))." -ForegroundColor Green
} else {
  Start-Process pwsh -WorkingDirectory $MainRepo -ArgumentList @("-NoExit", "-NoProfile", "-ExecutionPolicy", "Bypass", "-File", $launchA)
  if ($laneB) { Start-Process pwsh -WorkingDirectory $WorktreePath -ArgumentList @("-NoExit", "-NoProfile", "-ExecutionPolicy", "Bypass", "-File", $launchB) }
  if (-not $NoAssets) { Start-Process pwsh -WorkingDirectory $MainRepo -ArgumentList @("-NoExit", "-NoProfile", "-ExecutionPolicy", "Bypass", "-File", $launchC) }
  Write-Host "Launched all lanes in PowerShell windows (sync watchdog PID=$($syncProc.Id))." -ForegroundColor Green
}
Write-Host "To stop cleanly and run a final sync: make workmax-turbo-stop" -ForegroundColor Yellow
