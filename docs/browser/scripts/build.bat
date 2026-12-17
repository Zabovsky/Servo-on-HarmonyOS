@echo off
setlocal EnableExtensions EnableDelayedExpansion

REM Phase 5 only entry for product builds. Feature work (phases 0-4) must not
REM invoke mach/cargo/hvigor/DevEco Build ad-hoc - use this script instead.
REM
REM Usage:
REM   build.bat windows [PowerShell switches...]
REM   build.bat ohos    [PowerShell switches...]

set "SCRIPTS=%~dp0"
set "TARGET=%~1"

if "%TARGET%"=="" goto usage
if /I "%TARGET%"=="help" goto usage
if /I "%TARGET%"=="-h" goto usage
if /I "%TARGET%"=="--help" goto usage

REM shift does not update %* - rebuild remaining args manually
set "FORWARD="
shift
:collect
if "%~1"=="" goto dispatch
if defined FORWARD (
  set "FORWARD=!FORWARD! %1"
) else (
  set "FORWARD=%1"
)
shift
goto collect

:dispatch
if /I "%TARGET%"=="windows" goto windows
if /I "%TARGET%"=="win" goto windows
if /I "%TARGET%"=="desktop" goto windows
if /I "%TARGET%"=="ohos" goto ohos
if /I "%TARGET%"=="harmony" goto ohos
if /I "%TARGET%"=="harmonyos" goto ohos

echo Unknown target: %TARGET%
goto usage

:windows
powershell -NoProfile -ExecutionPolicy Bypass -File "%SCRIPTS%Build-Windows.ps1" !FORWARD!
exit /b %ERRORLEVEL%

:ohos
powershell -NoProfile -ExecutionPolicy Bypass -File "%SCRIPTS%Build-Ohos.ps1" !FORWARD!
exit /b %ERRORLEVEL%

:usage
echo.
echo Servo product builds - Phase 5 bat-only entry
echo.
echo   %~nx0 windows [PowerShell switches...]
echo   %~nx0 ohos    [PowerShell switches...]
echo.
echo Windows switches: -SkipBootstrap  -Jobs N  -NoSmoke  -SmokeUrl URL  -SmokeSeconds N
echo OHOS switches:    -Bootstrap  -SkipBuild  -SkipPackage  -SkipInstall
echo                   -Flavor harmonyos  -SigningConfigPath PATH
echo.
echo Examples:
echo   %~nx0 windows
echo   %~nx0 windows -SkipBootstrap -Jobs 2
echo   %~nx0 ohos
echo   %~nx0 ohos -SkipBuild -SkipInstall
echo   %~nx0 ohos -Bootstrap
echo.
echo Docs: docs\browser\BUILD_WINDOWS.md  docs\browser\BUILD_HARMONY.md
echo Status after a run: docs\browser\DEVELOPMENT_STATUS.md
echo.
exit /b 2
