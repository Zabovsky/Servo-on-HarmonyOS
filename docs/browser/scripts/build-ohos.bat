@echo off
REM Convenience wrapper to build.bat ohos (harmonyos flavor)
call "%~dp0build.bat" ohos %*
exit /b %ERRORLEVEL%
