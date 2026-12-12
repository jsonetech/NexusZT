param(
    [Parameter(Mandatory = $true)]
    [string]$AgentCommand,
    [string]$TckTag = "v0.5.0",
    [string]$AuthMethod = "",
    [string]$OutDir = "target/tck-reports",
    [string]$Filter = "",
    [switch]$CacheLaneA
)

$ErrorActionPreference = "Stop"
New-Item -ItemType Directory -Force -Path $OutDir | Out-Null
$OutDir = (Resolve-Path $OutDir).Path
$WorkDir = (Get-Location).Path

$authFlags = @()
if ($AuthMethod -ne "") {
    $authFlags = @("--auth-method", $AuthMethod)
}
$filterFlags = @()
if ($Filter -ne "") {
    $filterFlags = @("-k", $Filter)
}

# shell-words inside agent-client-protocol-conductor treats `\` as an escape char on Windows.
$agentPosix = $AgentCommand -replace '\\', '/'
$cancelPrompt = "Run a long cancelable background task"
$tckSource = "git+https://github.com/agentclientprotocol/acp-tck@$TckTag"

# Compute Lane A cache key: (agent binary sha256, TckTag, SDK version, SDK schema version in Cargo.lock)
$agentHash = if (Test-Path $AgentCommand) { (Get-FileHash $AgentCommand -Algorithm SHA256).Hash } else { $AgentCommand }
$sdkMatch = Select-String -Path "Cargo.lock" -Pattern '^name = "agent-client-protocol"$' -Context 0,1 | Select-Object -First 1
$sdkVer = if ($sdkMatch) { ($sdkMatch.Context.PostContext -join "").Split('"')[1] } else { "unknown" }
$schemaMatch = Select-String -Path "Cargo.lock" -Pattern '^name = "agent-client-protocol-schema"$' -Context 0,1 | Select-Object -First 1
$sdkSchemaVer = if ($schemaMatch) { ($schemaMatch.Context.PostContext -join "").Split('"')[1] } else { "unknown" }
$cacheKey = "$agentHash|$TckTag|$sdkVer|$sdkSchemaVer|$Filter"
$cacheMetaPath = "$OutDir/lane-a-cache.txt"
$useCachedA = $CacheLaneA -and (Test-Path "$OutDir/report-A.json") -and (Test-Path $cacheMetaPath) -and ((Get-Content $cacheMetaPath -Raw).Trim() -eq $cacheKey)

Write-Host "==> Prebuilding nexus-acp-proxy"
cargo build --release -p nexus-acp-nexus --bin nexus-acp-proxy
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
$proxyBin = ((Resolve-Path "target/release/nexus-acp-proxy.exe").Path) -replace '\\', '/'

Write-Host "==> Ensuring acp-tck ($TckTag) is installed"
uv tool install --force "git+https://github.com/agentclientprotocol/acp-tck@$TckTag"
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

Write-Host "==> Running Lane A & Lane B in parallel (TckTag=$TckTag)"
$jobA = $null
if (-not $useCachedA) {
    $jobA = Start-Job -ScriptBlock {
        param($wd, $out, $auth, $flt, $cp, $cmd)
        $ErrorActionPreference = "Continue"
        Set-Location $wd
        & acp-tck --report-json "$out/report-A.json" --startup-timeout 45 --timeout 90 --test-timeout 300 --cancel-prompt $cp @auth @flt -- $cmd
        exit $LASTEXITCODE
    } -ArgumentList $WorkDir, $OutDir, $authFlags, $filterFlags, $cancelPrompt, $AgentCommand
} else {
    Write-Host "==> Lane A cache hit ($TckTag)"
}

$jobB = Start-Job -ScriptBlock {
    param($wd, $out, $auth, $flt, $cp, $cmd)
    $ErrorActionPreference = "Continue"
    Set-Location $wd
    & acp-tck --report-json "$out/report-B.json" --startup-timeout 45 --timeout 90 --test-timeout 300 --cancel-prompt $cp @auth @flt -- agent-client-protocol-conductor agent $cmd
    exit $LASTEXITCODE
} -ArgumentList $WorkDir, $OutDir, $authFlags, $filterFlags, $cancelPrompt, $agentPosix

if ($jobA) {
    Wait-Job $jobA | Out-Null
    Receive-Job $jobA
    Remove-Job $jobA
    Set-Content -Path $cacheMetaPath -Value $cacheKey -NoNewline
}
Wait-Job $jobB | Out-Null
Receive-Job $jobB
Remove-Job $jobB

Write-Host "==> Lane C (conductor + nexus-acp-proxy + agent)"
& acp-tck `
    --report-json "$OutDir/report-C.json" --startup-timeout 45 --timeout 90 --test-timeout 300 --cancel-prompt $cancelPrompt @authFlags @filterFlags -- `
    agent-client-protocol-conductor agent $proxyBin $agentPosix

Write-Host "==> Diffing B -> C (redacted: id + status + tier_counts + triplet only)"
$outDirPy = $OutDir -replace '\\', '/'
python -c @"
import json, sys
a = json.load(open('$outDirPy/report-A.json'))
b = json.load(open('$outDirPy/report-B.json'))
c = json.load(open('$outDirPy/report-C.json'))
triplets = {(doc.get('tck_version'), doc.get('schema_revision')) for doc in (a, b, c)}
print(f'3-Pin Triplet: tck_version={a.get("tck_version")} | tck_schema_rev={a.get("schema_revision")} | sdk=$sdkVer | sdk_schema=$sdkSchemaVer')
assert len(triplets) == 1, f'Version/schema mismatch across lanes: {triplets}'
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
slowest = sorted(
    [(t.get('duration_s', 0), t.get('nodeid', '')) for r in c.get('requirements', []) for t in r.get('tests', [])],
    reverse=True
)[:3]
print('Top-3 slowest Lane C tests:', slowest)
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
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
