#!/usr/bin/env pwsh
# Windows MSVC environment setup for NexusZT cargo builds.
#
# Usage:
#   pwsh -File scripts/windows-msvc-env.ps1 -- cargo check -p nexus-gateway
#   pwsh -File scripts/windows-msvc-env.ps1 -- cargo test -p nexus-gateway --locked
#   pwsh -File scripts/windows-msvc-env.ps1 -VsVarsPath "C:\...\vcvarsall.bat" -Arch x64 -- cargo check -p nexus-gateway
#
# Locates vcvarsall.bat (via vswhere.exe first, then common paths), imports the
# full MSVC/Windows SDK environment into this PowerShell process, forces English
# compiler output (VSLANG=1033) for cc-rs/aws-lc-sys compatibility, and runs the
# requested command.

Set-StrictMode -Version Latest
$ErrorActionPreference = "Stop"

# Parse wrapper flags manually so PowerShell never misinterprets `--` or cargo flags.
$VsVarsPath = ""
$Arch = "x64"
$Command = New-Object System.Collections.Generic.List[string]
$i = 0
while ($i -lt $args.Count) {
    $tok = [string]$args[$i]
    if ($tok -eq "--") {
        $i++
        while ($i -lt $args.Count) {
            $Command.Add([string]$args[$i])
            $i++
        }
        break
    } elseif ($tok -eq "-VsVarsPath" -and ($i + 1) -lt $args.Count) {
        $VsVarsPath = [string]$args[$i + 1]
        $i += 2
    } elseif ($tok -eq "-Arch" -and ($i + 1) -lt $args.Count) {
        $Arch = [string]$args[$i + 1]
        $i += 2
    } else {
        while ($i -lt $args.Count) {
            $Command.Add([string]$args[$i])
            $i++
        }
        break
    }
}

function Find-VsVarsAll {
    $vswhere = "${env:ProgramFiles(x86)}\Microsoft Visual Studio\Installer\vswhere.exe"
    if (Test-Path $vswhere) {
        $installPaths = & $vswhere -all -products * -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath 2>$null
        foreach ($p in $installPaths) {
            if ($p) {
                $candidate = Join-Path $p "VC\Auxiliary\Build\vcvarsall.bat"
                if (Test-Path $candidate) {
                    return $candidate
                }
            }
        }
    }

    $fallbacks = @(
        "C:\Program Files (x86)\Microsoft Visual Studio\18\BuildTools\VC\Auxiliary\Build\vcvarsall.bat",
        "C:\Program Files\Microsoft Visual Studio\18\BuildTools\VC\Auxiliary\Build\vcvarsall.bat",
        "C:\Program Files\Microsoft Visual Studio\18\Community\VC\Auxiliary\Build\vcvarsall.bat",
        "C:\Program Files\Microsoft Visual Studio\18\Professional\VC\Auxiliary\Build\vcvarsall.bat",
        "C:\Program Files\Microsoft Visual Studio\18\Enterprise\VC\Auxiliary\Build\vcvarsall.bat",
        "C:\Program Files (x86)\Microsoft Visual Studio\2022\BuildTools\VC\Auxiliary\Build\vcvarsall.bat",
        "C:\Program Files\Microsoft Visual Studio\2022\BuildTools\VC\Auxiliary\Build\vcvarsall.bat",
        "C:\Program Files\Microsoft Visual Studio\2022\Community\VC\Auxiliary\Build\vcvarsall.bat",
        "C:\Program Files\Microsoft Visual Studio\2022\Professional\VC\Auxiliary\Build\vcvarsall.bat",
        "C:\Program Files\Microsoft Visual Studio\2022\Enterprise\VC\Auxiliary\Build\vcvarsall.bat"
    )
    foreach ($c in $fallbacks) {
        if (Test-Path $c) {
            return $c
        }
    }
    return $null
}

if ([string]::IsNullOrWhiteSpace($VsVarsPath)) {
    $VsVarsPath = Find-VsVarsAll
}

if ([string]::IsNullOrWhiteSpace($VsVarsPath) -or -not (Test-Path $VsVarsPath)) {
    Write-Error "vcvarsall.bat not found. Install Visual Studio or Build Tools with the C++ workload, or pass -VsVarsPath."
    exit 1
}

# Import environment variables from cmd.exe into this PowerShell process.
Write-Host "Importing MSVC environment from $VsVarsPath ($Arch)..."
$cmdLine = "call `"$VsVarsPath`" $Arch >nul && set"
$envDump = & cmd.exe /d /s /c $cmdLine
if ($LASTEXITCODE -ne 0) {
    Write-Error "Failed to run vcvarsall.bat (exit code $LASTEXITCODE)"
    exit $LASTEXITCODE
}

foreach ($line in $envDump) {
    if ($line -match '^([^=]+)=(.*)$') {
        $name = $matches[1]
        $value = $matches[2]
        [System.Environment]::SetEnvironmentVariable($name, $value, 'Process')
    }
}

# Force English diagnostics so cc-rs / cmake / aws-lc-sys parse cl.exe reliably.
if ([string]::IsNullOrWhiteSpace($env:VSLANG)) {
    $env:VSLANG = "1033"
}

# Work around MSVC 14.52 D8050 with cc-rs's -Z7 flag when building aws-lc-sys.
if ([string]::IsNullOrWhiteSpace($env:CARGO_PROFILE_DEV_DEBUG)) {
    $env:CARGO_PROFILE_DEV_DEBUG = "0"
}

# Ensure ~/.cargo/bin is on PATH when invoking cargo from minimal shells.
$cargoBin = Join-Path $env:USERPROFILE ".cargo\bin"
if ((Test-Path $cargoBin) -and (($env:PATH -split ';') -notcontains $cargoBin)) {
    $env:PATH = "$cargoBin;$env:PATH"
}

# Auto-detect protoc (required by basil-proto / prost-build) if not already set.
if ([string]::IsNullOrWhiteSpace($env:PROTOC) -and -not (Get-Command protoc.exe -ErrorAction SilentlyContinue)) {
    $wingetPkgs = Join-Path $env:LOCALAPPDATA "Microsoft\WinGet\Packages"
    $protocCandidates = @(
        "C:\ProgramData\chocolatey\bin\protoc.exe",
        "C:\protoc\bin\protoc.exe"
    )
    if (Test-Path $wingetPkgs) {
        $foundPkg = Get-ChildItem $wingetPkgs -Directory -Filter "Google.Protobuf*" -ErrorAction SilentlyContinue | Select-Object -First 1
        if ($foundPkg) {
            $protocCandidates = @((Join-Path $foundPkg.FullName "bin\protoc.exe")) + $protocCandidates
        }
    }
    foreach ($p in $protocCandidates) {
        if (Test-Path $p) {
            $env:PROTOC = $p
            break
        }
    }
}

# Avoid sporadic PermissionDenied from prost-build under AppData\Local\Temp.
$repoTmp = Join-Path (Split-Path $PSScriptRoot -Parent) "target\tmp"
if (-not (Test-Path $repoTmp)) {
    New-Item -ItemType Directory -Force -Path $repoTmp | Out-Null
}
$env:TMP = $repoTmp
$env:TEMP = $repoTmp

$cl = Get-Command cl.exe -ErrorAction SilentlyContinue
$link = Get-Command link.exe -ErrorAction SilentlyContinue
if (-not $cl -or -not $link) {
    Write-Error "cl.exe or link.exe not found on PATH after importing vcvarsall.bat"
    exit 1
}

Write-Host "MSVC environment ready: cl.exe=$($cl.Source), link.exe=$($link.Source)"

if ($Command.Count -eq 0) {
    Write-Host "No command specified. Usage: pwsh -File scripts/windows-msvc-env.ps1 -- cargo <command> [options]"
    exit 1
}

$exe = $Command[0]
Write-Host "Executing: $($Command -join ' ')"
if ($Command.Count -gt 1) {
    $cmdArgs = $Command.GetRange(1, $Command.Count - 1).ToArray()
    & $exe @cmdArgs
} else {
    & $exe
}
exit $LASTEXITCODE
