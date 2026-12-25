@echo off
rem Opens the installed Workspace over a copy of the example, never over your own notes. Delete the folder "try" to begin again.
if not exist "%~dp0try" xcopy /e /i /q "%~dp0example" "%~dp0try" >nul
set "WORKSPACE_FOLDER=%~dp0try"
start "" "%USERPROFILE%\tools\workspace\workspace.exe"
