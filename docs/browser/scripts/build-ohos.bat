@echo off
REM Convenience wrapper — double-click safe (forwards to build.bat ohos / harmonyos)
call "%~dp0build.bat" ohos %*
exit /b %ERRORLEVEL%
