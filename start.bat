@echo off
setlocal
set "ROOT_DIR=%~dp0"
if "%ROOT_DIR:~-1%"=="\" set "ROOT_DIR=%ROOT_DIR:~0,-1%"
cd /d "%ROOT_DIR%"

set "RUNTIME_BIN=%ROOT_DIR%\runtime\bin"
if exist "%RUNTIME_BIN%" (
    set "PATH=%RUNTIME_BIN%;%PATH%"
    set "ORT_DYLIB_PATH=%RUNTIME_BIN%\onnxruntime.dll"
)

set "APP_EXE=%ROOT_DIR%\roarel.exe"
if not exist "%APP_EXE%" (
    set "APP_EXE=%ROOT_DIR%\target\release\roarel.exe"
)
if not exist "%APP_EXE%" (
    echo Building release binary first...
    cargo build --offline --release -p roarel
    if errorlevel 1 (
        echo Build failed.
        pause
        exit /b 1
    )
)

start "" "%APP_EXE%"
endlocal
