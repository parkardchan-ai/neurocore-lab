$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest
$projectRoot = Split-Path -Parent $PSScriptRoot
Push-Location -LiteralPath $projectRoot
function Invoke-Cargo {
    param([string[]] $CargoArgs)
    & cargo @CargoArgs
    if ($LASTEXITCODE -ne 0) { throw "cargo failed with exit code $LASTEXITCODE" }
}
try {
    Invoke-Cargo -CargoArgs @('fmt', '--all', '--', '--check')
    Invoke-Cargo -CargoArgs @('clippy', '--locked', '--offline', '--all-targets', '--', '-D', 'warnings')
    Invoke-Cargo -CargoArgs @('test', '--locked', '--offline')
    Invoke-Cargo -CargoArgs @('test', '--release', '--locked', '--offline')
    $first = @(Invoke-Cargo -CargoArgs @('run', '--quiet', '--release', '--locked', '--offline', '--', '--ticks', '20'))
    $second = @(Invoke-Cargo -CargoArgs @('run', '--quiet', '--release', '--locked', '--offline', '--', '--ticks', '20'))
    $expected = @(Get-Content -LiteralPath 'fixtures/demo-20.jsonl')
    if (($first -join "`n") -cne ($expected -join "`n")) { throw 'Golden trace differs' }
    if (($first -join "`n") -cne ($second -join "`n")) { throw 'Repeated trace differs' }
    Write-Output 'PASS: formatting, lint, debug/release tests, golden trace, repeatability'
} finally {
    Pop-Location
}
