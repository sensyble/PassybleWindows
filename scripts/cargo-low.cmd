@echo off
rem Runs cargo at idle CPU priority; child processes (rustc, the linker) inherit it.
start "" /b /wait /low cargo %*
exit /b %errorlevel%
