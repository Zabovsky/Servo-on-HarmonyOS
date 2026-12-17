@echo off
REM Convenience wrapper to build.bat windows
call "%~dp0build.bat" windows %*
exit /b %ERRORLEVEL%
