@echo off
rem Opens the board over a copy, so that the sample stays as it is. Delete try.board to begin again.
if not exist "%~dp0try.board" copy "%~dp0login.board" "%~dp0try.board" >nul
set "BOARD=%~dp0try.board"
start "" "%~dp0board.exe"
