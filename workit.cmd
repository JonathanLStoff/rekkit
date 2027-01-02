@echo off
setlocal
cd /d "%~dp0"
set "RK_PY="
py -3 --version >nul 2>&1 && set "RK_PY=py -3"
if not defined RK_PY python --version >nul 2>&1 && set "RK_PY=python"
if not defined RK_PY (
  echo [workit] Python 3.11 or newer is required.
  echo   Install it with: winget install Python.Python.3.13
  echo   Or download from: https://www.python.org/downloads/
  exit /b 1
)
%RK_PY% "%~dp0scripts\preflight.py" --launch %*
exit /b %ERRORLEVEL%
