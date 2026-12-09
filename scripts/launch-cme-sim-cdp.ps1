# Launches the CME Group Trading Simulator in an isolated Chrome CDP profile on port 9222
# so NEXUS-ZT agents can attach via /v1/desk/cme-sim/* without closing your main Chrome.

param(
    [int]$Port = 9222,
    [string]$AppUrl = "https://www.cmegroup.com/trading_simulator"
)

$chromeExe = "C:\Program Files\Google\Chrome\Application\chrome.exe"
if (-not (Test-Path $chromeExe)) {
    Write-Error "chrome.exe not found at $chromeExe"
    exit 1
}

$profileDir = Join-Path $env:LOCALAPPDATA "nexus-zt\cme-sim-cdp-profile"
New-Item -ItemType Directory -Force -Path $profileDir | Out-Null

$argsList = @(
    "--remote-debugging-port=$Port",
    "--user-data-dir=$profileDir",
    "--app=$AppUrl"
)

Start-Process -FilePath $chromeExe -ArgumentList $argsList
Write-Host "CME Trading Simulator launched with CDP on http://127.0.0.1:$Port"
