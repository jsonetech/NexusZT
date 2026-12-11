param(
    [Parameter(Mandatory = $true)]
    [string]$AgentCommand,
    [string]$TckTag = "main",
    [string]$AuthMethod = "",
    [string]$OutDir = "target/tck-reports"
)

$ErrorActionPreference = "Stop"
New-Item -ItemType Directory -Force -Path $OutDir | Out-Null

$authFlags = @()
if ($AuthMethod -ne "") {
    $authFlags = @("--auth-method", $AuthMethod)
}

Write-Host "==> Lane A (baseline agent)"
uvx --from "git+https://github.com/agentclientprotocol/acp-tck@$TckTag" acp-tck `
    --report-json "$OutDir/report-A.json" --timeout 90 --test-timeout 300 @authFlags -- $AgentCommand

Write-Host "==> Lane B (conductor + agent)"
uvx --from "git+https://github.com/agentclientprotocol/acp-tck@$TckTag" acp-tck `
    --report-json "$OutDir/report-B.json" --timeout 90 --test-timeout 300 @authFlags -- `
    agent-client-protocol-conductor agent $AgentCommand

Write-Host "==> Lane C (conductor + nexus-acp-proxy + agent)"
cargo build --release -p nexus-acp-nexus --bin nexus-acp-proxy
$proxyBin = (Resolve-Path "target/release/nexus-acp-proxy.exe").Path
uvx --from "git+https://github.com/agentclientprotocol/acp-tck@$TckTag" acp-tck `
    --report-json "$OutDir/report-C.json" --timeout 90 --test-timeout 300 @authFlags -- `
    agent-client-protocol-conductor agent $proxyBin $AgentCommand

Write-Host "==> Diffing B -> C (redacted: requirement_id + status only)"
python -c @"
import json, sys
b = json.load(open('$OutDir/report-B.json'))
c = json.load(open('$OutDir/report-C.json'))
b_map = {r['requirement_id']: r['status'] for r in b.get('requirements', [])}
c_map = {r['requirement_id']: r['status'] for r in c.get('requirements', [])}
regressions = [k for k, v in b_map.items() if v == 'PASS' and c_map.get(k) == 'FAIL']
b_skip = sum(1 for v in b_map.values() if v == 'SKIPPED')
c_skip = sum(1 for v in c_map.values() if v == 'SKIPPED')
print(f'B->C regressions (PASS->FAIL): {len(regressions)} {regressions}')
print(f'SKIPPED count: B={b_skip}, C={c_skip}')
if regressions or c_skip > b_skip:
    sys.exit(1)
"@
