@echo off
setlocal
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0scripts\run-win-test.ps1" %*
set "EXIT_CODE=%ERRORLEVEL%"
echo.
echo [xingyue] finished with exit code %EXIT_CODE%.
if not defined XINGYUE_NO_PAUSE pause
exit /b %EXIT_CODE%
