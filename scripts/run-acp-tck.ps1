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

# shell-words inside agent-client-protocol-conductor treats `\` as an escape char on Windows.
$agentPosix = $AgentCommand -replace '\\', '/'

$cancelPrompt = "Run a long cancelable background task"

Write-Host "==> Lane A (baseline agent)"
uvx --from "git+https://github.com/agentclientprotocol/acp-tck@$TckTag" acp-tck `
    --report-json "$OutDir/report-A.json" --timeout 90 --test-timeout 300 --cancel-prompt $cancelPrompt @authFlags -- $AgentCommand

Write-Host "==> Lane B (conductor + agent)"
uvx --from "git+https://github.com/agentclientprotocol/acp-tck@$TckTag" acp-tck `
    --report-json "$OutDir/report-B.json" --timeout 90 --test-timeout 300 --cancel-prompt $cancelPrompt @authFlags -- `
    agent-client-protocol-conductor agent $agentPosix

Write-Host "==> Lane C (conductor + nexus-acp-proxy + agent)"
cargo build --release -p nexus-acp-nexus --bin nexus-acp-proxy
$proxyBin = ((Resolve-Path "target/release/nexus-acp-proxy.exe").Path) -replace '\\', '/'
uvx --from "git+https://github.com/agentclientprotocol/acp-tck@$TckTag" acp-tck `
    --report-json "$OutDir/report-C.json" --timeout 90 --test-timeout 300 --cancel-prompt $cancelPrompt @authFlags -- `
    agent-client-protocol-conductor agent $proxyBin $agentPosix

Write-Host "==> Diffing B -> C (redacted: id + status + tier_counts only)"
python -c @"
import json, sys
a = json.load(open('$OutDir/report-A.json'))
b = json.load(open('$OutDir/report-B.json'))
c = json.load(open('$OutDir/report-C.json'))
for label, doc in [('Lane A', a), ('Lane B', b), ('Lane C', c)]:
    v = doc.get('verdict', {})
    conf = v.get('conformant')
    tc = v.get('tier_counts')
    print(f'{label}: conformant={conf} tier_counts={tc}')
key_ids = ('ACP-CANCEL-001', 'ACP-CANCEL-002', 'ACP-JSONRPC-007', 'ACP-PERM-001', 'ACP-PERM-002')
for label, doc in [('A', a), ('B', b), ('C', c)]:
    rmap = {r['id']: r['status'] for r in doc.get('requirements', [])}
    summary = {k: rmap.get(k) for k in key_ids}
    print(f'Key reqs {label}: {summary}')
b_map = {r['id']: r['status'] for r in b.get('requirements', [])}
c_map = {r['id']: r['status'] for r in c.get('requirements', [])}
regressions = [k for k, v in b_map.items() if v == 'PASS' and c_map.get(k) == 'FAIL']
b_skip = sum(1 for v in b_map.values() if v == 'SKIPPED')
c_skip = sum(1 for v in c_map.values() if v == 'SKIPPED')
print(f'B->C regressions (PASS->FAIL): {len(regressions)} {regressions}')
print(f'SKIPPED count: B={b_skip}, C={c_skip}')
if regressions or c_skip > b_skip:
    sys.exit(1)
"@
