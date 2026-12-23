@echo off
setlocal
title Coffee build

rem Builds the Coffee app exe and copies it into the build folder.

set "ROOT=%~dp0"
cd /d "%ROOT%"

echo == Coffee build ==
echo.

rem Rust toolchain, in case it is not on PATH yet.
set "PATH=%USERPROFILE%\.cargo\bin;%PATH%"
where cargo >nul 2>nul
if errorlevel 1 goto :norust

rem Visual Studio build tools: the linker (link.exe) comes from here.
set "VSWHERE=%ProgramFiles(x86)%\Microsoft Visual Studio\Installer\vswhere.exe"
set "VS="
if not exist "%VSWHERE%" goto :aftervs
for /f "usebackq delims=" %%i in (`"%VSWHERE%" -latest -products * -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath`) do set "VS=%%i"
:aftervs
if not defined VS goto :novs
if not exist "%VS%\VC\Auxiliary\Build\vcvars64.bat" goto :novs
echo Using Visual Studio at %VS%
call "%VS%\VC\Auxiliary\Build\vcvars64.bat" >nul
goto :packages
:novs
echo Visual Studio build tools were not found. The C++ workload is needed to link the app.

:packages
if exist "node_modules" goto :build
echo Installing frontend packages
call npm install
if errorlevel 1 goto :failed

:build
echo.
echo Building the app. The first run takes a few minutes.
call npm run tauri build -- --no-bundle
if errorlevel 1 goto :failed

set "EXE="
if exist "src-tauri\target\release\coffee.exe" set "EXE=src-tauri\target\release\coffee.exe"
if exist "src-tauri\target\release\Coffee.exe" set "EXE=src-tauri\target\release\Coffee.exe"
if not defined EXE goto :noexe

if not exist "build" mkdir "build"
copy /y "%EXE%" "build\Coffee.exe" >nul
if errorlevel 1 goto :nocopy

echo.
echo Done. The app is at %ROOT%build\Coffee.exe
exit /b 0

:norust
echo Rust was not found. Install it from https://rustup.rs and run this script again.
exit /b 1

:noexe
echo Could not find the built exe in src-tauri\target\release.
exit /b 1

:nocopy
echo Could not copy the exe into the build folder.
exit /b 1

:failed
echo.
echo The build failed.
exit /b 1
