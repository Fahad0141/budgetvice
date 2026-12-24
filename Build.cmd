@echo off
rem Builds dist\BudgetVice. What it needs is in the README.
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0scripts\build.ps1" %*
if errorlevel 1 (echo. & echo The build failed.)
pause
