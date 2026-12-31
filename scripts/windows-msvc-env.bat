@echo off
REM Windows MSVC environment setup for NexusZT cargo builds.
REM
REM Usage:
REM   scripts\windows-msvc-env.bat cargo check -p nexus-gateway
REM   scripts\windows-msvc-env.bat cargo test -p nexus-gateway --locked
REM
REM This script locates vcvarsall.bat, sources it to set up the MSVC toolchain
REM environment (cl.exe, link.exe, Windows SDK includes/libs), then executes
REM the remaining arguments as a cargo command.
REM
REM Without this environment, aws-lc-sys (and its C dependency jitterentropy)
REM cannot compile on Windows because cl.exe is not on PATH and the Windows SDK
%include/lib paths are missing.

setlocal enabledelayedexpansion

REM Locate vcvarsall.bat
set "VSVARS_PATH=C:\Program Files (x86)\Microsoft Visual Studio\18\BuildTools\VC\Auxiliary\Build\vcvarsall.bat"

if not exist "%VSVARS_PATH%" (
    echo Searching for vcvarsall.bat in common locations...
    for %%f in (
        "C:\Program Files\Microsoft Visual Studio\2022\BuildTools\VC\Auxiliary\Build\vcvarsall.bat"
        "C:\Program Files (x86)\Microsoft Visual Studio\2022\BuildTools\VC\Auxiliary\Build\vcvarsall.bat"
        "C:\Program Files\Microsoft Visual Studio\18\BuildTools\VC\Auxiliary\Build\vcvarsall.bat"
        "C:\Program Files (x86)\Microsoft Visual Studio\18\BuildTools\VC\Auxiliary\Build\vcvarsall.bat"
    ) do (
        if exist "%%f" (
            set "VSVARS_PATH=%%f"
            goto found
        )
    )
    echo ERROR: vcvarsall.bat not found in any common location.
    echo Install Visual Studio Build Tools with the C++ workload.
    exit /b 1
)

:found
echo Sourcing %VSVARS_PATH% for architecture x64...
call "%VSVARS_PATH%" x64
if errorlevel 1 (
    echo ERROR: Failed to source vcvarsall.bat
    exit /b 1
)

REM Verify cl.exe and link.exe are available
where cl.exe >nul 2>&1
if errorlevel 1 (
    echo ERROR: cl.exe not found after sourcing vcvarsall.bat
    exit /b 1
)
where link.exe >nul 2>&1
if errorlevel 1 (
    echo ERROR: link.exe not found after sourcing vcvarsall.bat
    exit /b 1
)

echo MSVC environment ready.

REM Add cargo to PATH
set "CARGO_PATH=%USERPROFILE%\.cargo\bin"
if exist "%CARGO_PATH%" (
    set "PATH=%CARGO_PATH%;%PATH%"
)

REM Execute the remaining arguments (the cargo command)
if "%~1"=="" (
    echo No command specified.
    echo Usage: scripts\windows-msvc-env.bat cargo <command> [options]
    exit /b 1
)

echo Executing: %*
%*

exit /b %errorlevel%
