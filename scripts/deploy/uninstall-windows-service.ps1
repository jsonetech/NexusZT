<#
.SYNOPSIS
    Stop and remove the NEXUS-ZT Gateway v5.0 Windows service.

.DESCRIPTION
    Stops the service (if running) and deletes it via `sc.exe`. Run from an
    elevated (Administrator) PowerShell session.

.PARAMETER ServiceName
    SCM service name to remove. Defaults to `nexus-zt-v5`.

.EXAMPLE
    .\uninstall-windows-service.ps1
    .\uninstall-windows-service.ps1 -ServiceName nexus-zt-v5
#>
[CmdletBinding()]
param(
    [string]$ServiceName = "nexus-zt-v5"
)

$ErrorActionPreference = "Stop"

$service = Get-Service -Name $ServiceName -ErrorAction SilentlyContinue
if (-not $service) {
    Write-Host "Service '$ServiceName' is not installed. Nothing to do."
    return
}

if ($service.Status -ne "Stopped") {
    Write-Host "Stopping service '$ServiceName'..."
    & sc.exe stop $ServiceName | Out-Host
    (Get-Service -Name $ServiceName).WaitForStatus("Stopped", (New-TimeSpan -Seconds 30))
}

Write-Host "Deleting service '$ServiceName'..."
& sc.exe delete $ServiceName | Out-Host
if ($LASTEXITCODE -ne 0) {
    throw "sc.exe delete failed with exit code $LASTEXITCODE."
}

Write-Host "Service '$ServiceName' removed."