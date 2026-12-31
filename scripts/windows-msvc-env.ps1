#!/usr/bin/env pwsh
# Windows MSVC environment setup for NexusZT cargo builds.
#
# Usage:
#   pwsh -File scripts/windows-msvc-env.ps1 -- cargo check -p nexus-gateway
#   pwsh -File scripts/windows-msvc-env.ps1 -- cargo test -p nexus-gateway --locked
#
# This script locates vcvarsall.bat, sources it to set up the MSVC toolchain
# environment (cl.exe, link.exe, Windows SDK includes/libs), then executes the
# remaining arguments as a cargo command.
#
# Without this environment, aws-lc-sys (and its C dependency jitterentropy)
# cannot compile on Windows because cl.exe is not on PATH and the Windows SDK
# include/lib paths are missing.

param(
    [Parameter(Mandatory = $false)]
    [string]$VsVarsPath = "C:\Program Files (x86)\Microsoft Visual Studio\18\BuildTools\VC\Auxiliary\Build\vcvarsall.bat",

    [Parameter(Mandatory = $false)]
    [string]$Arch = "x64"
)

# Locate vcvarsall.bat
if (-not (Test-Path $VsVarsPath)) {
    Write-Error "vcvarsall.bat not found at: $VsVarsPath"
    Write-Host "Searching common locations..."
    $candidates = @(
        "C:\Program Files\Microsoft Visual Studio\2022\BuildTools\VC\Auxiliary\Build\vcvarsall.bat",
        "C:\Program Files (x86)\Microsoft Visual Studio\2022\BuildTools\VC\Auxiliary\Build\vcvarsall.bat",
        "C:\Program Files\Microsoft Visual Studio\18\BuildTools\VC\Auxiliary\Build\vcvarsall.bat",
        "C:\Program Files (x86)\Microsoft Visual Studio\18\BuildTools\VC\Auxiliary\Build\vcvarsall.bat"
    )
    $found = $null
    foreach ($c in $candidates) {
        if (Test-Path $c) {
            $found = $c
            break
        }
    }
    if ($found) {
        Write-Host "Found vcvarsall.bat at: $found"
        $VsVarsPath = $found
    } else {
        Write-Error "vcvarsall.bat not found in any common location. Install Visual Studio Build Tools with the C++ workload."
        exit 1
    }
}

# Source vcvarsall.bat to set up the MSVC environment
Write-Host "Sourcing $VsVarsPath for architecture $Arch..."
& "$VsVarsPath" $Arch | Out-Null
if ($LASTEXITCODE -ne 0) {
    Write-Error "Failed to source vcvarsall.bat (exit code $LASTEXITCODE)"
    exit 1
}

# Verify cl.exe and link.exe are available
$cl = Get-Command cl.exe -ErrorAction SilentlyContinue
$link = Get-Command link.exe -ErrorAction SilentlyContinue
if (-not $cl) {
    Write-Error "cl.exe not found after sourcing vcvarsall.bat"
    exit 1
}
if (-not $link) {
    Write-Error "link.exe not found after sourcing vcvarsall.bat"
    exit 1
}

Write-Host "MSVC environment ready: cl.exe at $($cl.Source), link.exe at $($link.Source)"

# Execute the remaining arguments (the cargo command)
$args = $args
if ($args.Count -eq 0) {
    Write-Host "No command specified. Usage: pwsh -File scripts/windows-msvc-env.ps1 -- cargo <command> [options]"
    exit 1
}

Write-Host "Executing: $args"
& $args
exit $LASTEXITCODE
