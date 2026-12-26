@echo off
setlocal
cd /d "%~dp0"
where bash >nul 2>&1
if errorlevel 1 (
  echo [workit] Git Bash not found on PATH. Install Git for Windows: https://git-scm.com/download/win
  exit /b 1
)
bash "%~dp0scripts\qa\run-workit.sh" %*
exit /b %ERRORLEVEL%
