<#
.SYNOPSIS
    Register, start, and manage the NEXUS-ZT Gateway v5.0 Windows service.

.DESCRIPTION
    Wraps `sc.exe` to create a service that runs the built `nexus-gateway`
    binary under the Service Control Manager. The binary's Windows entry point
    (`nexus_gateway::service::run`) hands control to the SCM dispatcher.

    This script does NOT contain secrets. It references an environment file and
    a config path that the deployer provides on the host.

.PARAMETER InstallDir
    Directory containing the built `target\release\nexus-gateway.exe` and `config\`.
    Defaults to the current directory.

.PARAMETER ServiceName
    SCM service name. Defaults to `nexus-zt-v5`.

.PARAMETER ConfigPath
    Path to the v5 TOML config passed via NEXUS_ZT_CONFIG. Defaults to
    `<InstallDir>\config\nexus-zt-v5.toml`.

.PARAMETER EnvFile
    Path to a file of environment variables (NEXUS_ZT_TOKEN, NVIDIA_API_KEY, ...).
    The file is loaded into the service environment. Keep it ACL-restricted.

.EXAMPLE
    .\install-windows-service.ps1 -InstallDir C:\nexus-zt-v5
    .\install-windows-service.ps1 -InstallDir C:\nexus-zt-v5 -Start

.EXAMPLE
    .\uninstall-windows-service.ps1 -ServiceName nexus-zt-v5
#>
[CmdletBinding()]
param(
    [string]$InstallDir = (Get-Location).Path,
    [string]$ServiceName = "nexus-zt-v5",
    [string]$ConfigPath,
    [string]$EnvFile,
    [switch]$Start
)

$ErrorActionPreference = "Stop"

if (-not $ConfigPath) {
    $ConfigPath = Join-Path $InstallDir "config\nexus-zt-v5.toml"
}

$binary = Join-Path $InstallDir "target\release\nexus-gateway.exe"
if (-not (Test-Path -LiteralPath $binary)) {
    throw "Gateway binary not found at '$binary'. Build it first: cargo build --release -p nexus-gateway"
}
if (-not (Test-Path -LiteralPath $ConfigPath)) {
    throw "Config file not found at '$ConfigPath'."
}

Write-Host "Registering Windows service '$ServiceName' -> $binary"

# Create the service. `sc.exe create` sets the binary path; the environment
# (including NEXUS_ZT_CONFIG and secrets) is configured separately below.
#
# INTEGRATION NOTE: the Windows service entry point is
# `nexus_gateway::service::run`, which hands control to the SCM dispatcher.
# Wire it into `main` behind `#[cfg(windows)]` (for example, dispatch to
# `service::run()` when the process is started by the SCM) so the binary
# performs the SCM handshake instead of running the console bootstrap.
$binPath = "`"$binary`""
Write-Host "binPath: $binPath"
Write-Host "NEXUS_ZT_CONFIG: $ConfigPath"

# Create the service. `sc.exe create` sets the binary path; the environment
# (including NEXUS_ZT_CONFIG and secrets) is configured separately below.
& sc.exe create $ServiceName binPath= $binPath start= auto DisplayName= "NEXUS-ZT Gateway v5.0" | Out-Host
if ($LASTEXITCODE -ne 0) {
    throw "sc.exe create failed with exit code $LASTEXITCODE."
}

# Persist NEXUS_ZT_CONFIG (and optional secrets from EnvFile) as the service
# environment via the registry. This avoids embedding secrets in the binPath.
$serviceKey = "HKLM:\SYSTEM\CurrentControlSet\Services\$ServiceName"
Set-ItemProperty -Path $serviceKey -Name "Environment" -Value @{
    "NEXUS_ZT_CONFIG" = $ConfigPath
} -Type MultiString

if ($EnvFile) {
    if (-not (Test-Path -LiteralPath $EnvFile)) {
        throw "Environment file not found at '$EnvFile'."
    }
    $envValues = @{}
    Get-Content -LiteralPath $EnvFile | ForEach-Object {
        $line = $_.Trim()
        if ($line -and -not $line.StartsWith("#") -and $line.Contains("=")) {
            $idx = $line.IndexOf("=")
            $key = $line.Substring(0, $idx).Trim()
            $val = $line.Substring($idx + 1).Trim()
            $envValues[$key] = $val
        }
    }
    # Merge with NEXUS_ZT_CONFIG already set.
    $envValues["NEXUS_ZT_CONFIG"] = $ConfigPath
    $multi = @()
    foreach ($k in $envValues.Keys) {
        $multi += "$k=$($envValues[$k])"
    }
    Set-ItemProperty -Path $serviceKey -Name "Environment" -Value $multi -Type MultiString
    Write-Host "Loaded $($envValues.Count) environment entries from $EnvFile"
}

# Configure failure recovery: restart after 5s, three times.
& sc.exe failure $ServiceName reset= 86400 actions= restart/5000/restart/5000/restart/5000 | Out-Host

Write-Host "Service '$ServiceName' registered."
if ($Start) {
    Write-Host "Starting service '$ServiceName'..."
    & sc.exe start $ServiceName | Out-Host
    if ($LASTEXITCODE -ne 0) {
        throw "sc.exe start failed with exit code $LASTEXITCODE."
    }
    Write-Host "Service '$ServiceName' started."
}

Write-Host ""
Write-Host "Useful commands:"
Write-Host "  Get-Service $ServiceName"
Write-Host "  sc.exe query $ServiceName"
Write-Host "  Get-EventLog -LogName Application -Source '$ServiceName' -Newest 20"