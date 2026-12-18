@echo off
REM Convenience wrapper — double-click safe (forwards to build.bat windows)
call "%~dp0build.bat" windows %*
exit /b %ERRORLEVEL%
