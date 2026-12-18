@echo off
setlocal EnableExtensions EnableDelayedExpansion

REM Phase 5 only entry for product builds. Feature work (phases 0-4) must not
REM invoke mach/cargo/hvigor/DevEco Build ad-hoc - use this script instead.
REM
REM Usage:
REM   build.bat windows [PowerShell switches...]
REM   build.bat ohos    [PowerShell switches...]
REM
REM Double-click: shows a menu (window stays open). From Explorer prefer
REM build-windows.bat / build-ohos.bat. Set SERVO_BUILD_NO_PAUSE=1 to skip pause.

set "SCRIPTS=%~dp0"
set "TARGET=%~1"
set "EXITCODE=0"
set "RAN_BUILD="

REM Detect Explorer / cmd /c launch so the console does not vanish on exit.
set "NEED_PAUSE="
if /I not "%SERVO_BUILD_NO_PAUSE%"=="1" (
  echo/%CMDCMDLINE%| find /I "/c" >nul
  if not errorlevel 1 set "NEED_PAUSE=1"
)

if "%TARGET%"=="" goto menu
if /I "%TARGET%"=="help" goto usage
if /I "%TARGET%"=="-h" goto usage
if /I "%TARGET%"=="--help" goto usage
if /I "%TARGET%"=="/?" goto usage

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

:menu
echo.
echo Servo product builds - Phase 5 bat-only entry
echo.
echo   No target given. Choose one:
echo.
echo     [1] windows  - desktop servoshell
echo     [2] ohos     - HarmonyOS / OpenHarmony
echo     [3] help     - switches and examples
echo     [Q] quit
echo.
echo Tip: double-click build-windows.bat or build-ohos.bat to skip this menu.
echo.
choice /C 123Q /N /M "Select [1/2/3/Q]: "
if errorlevel 4 goto quit_ok
if errorlevel 3 goto usage
if errorlevel 2 (
  set "TARGET=ohos"
  set "FORWARD="
  goto dispatch
)
if errorlevel 1 (
  set "TARGET=windows"
  set "FORWARD="
  goto dispatch
)
goto quit_ok

:windows
echo.
echo Starting Windows build...
set "RAN_BUILD=1"
powershell -NoProfile -ExecutionPolicy Bypass -File "%SCRIPTS%Build-Windows.ps1" !FORWARD!
set "EXITCODE=!ERRORLEVEL!"
goto finish

:ohos
echo.
echo Starting OHOS / Harmony build...
set "RAN_BUILD=1"
powershell -NoProfile -ExecutionPolicy Bypass -File "%SCRIPTS%Build-Ohos.ps1" !FORWARD!
set "EXITCODE=!ERRORLEVEL!"
goto finish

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
echo Shortcuts: build-windows.bat   build-ohos.bat
echo Docs: docs\browser\BUILD_WINDOWS.md  docs\browser\BUILD_HARMONY.md
echo Status after a run: docs\browser\DEVELOPMENT_STATUS.md
echo.
set "EXITCODE=2"
goto finish

:quit_ok
set "EXITCODE=0"
goto finish

:finish
if defined RAN_BUILD if not "!EXITCODE!"=="0" (
  echo.
  echo Failed with exit code !EXITCODE!.
)
if defined NEED_PAUSE (
  echo.
  pause
)
exit /b !EXITCODE!
