$ErrorActionPreference = 'Stop'

$projectRoot = Split-Path -Parent $PSScriptRoot
$cargoManifest = Get-Content -LiteralPath (Join-Path $projectRoot 'src-tauri\Cargo.toml') -Raw
$packageManifest = Get-Content -LiteralPath (Join-Path $projectRoot 'package.json') -Raw
$sourceFiles = Get-ChildItem -LiteralPath (Join-Path $projectRoot 'src') -Recurse -File -Include *.ts,*.css
$rustFiles = Get-ChildItem -LiteralPath (Join-Path $projectRoot 'src-tauri\src') -Recurse -File -Include *.rs

$forbiddenDependencies = @('reqwest', 'ureq', 'axios', 'sentry', 'opentelemetry')
foreach ($dependency in $forbiddenDependencies) {
  if ($cargoManifest -match [regex]::Escape($dependency) -or $packageManifest -match [regex]::Escape($dependency)) {
    throw "Cliente de rede/telemetria não permitido encontrado: $dependency"
  }
}

$forbiddenCalls = @('fetch(', 'XMLHttpRequest', 'WebSocket(', 'https://aioson.com')
foreach ($call in $forbiddenCalls) {
  $match = @($sourceFiles + $rustFiles) | Select-String -SimpleMatch $call | Select-Object -First 1
  if ($null -ne $match) {
    throw "Chamada de rede não permitida encontrada em $($match.Path): $call"
  }
}

Write-Output 'OK: nenhum cliente HTTP, upload ou telemetria foi encontrado no código do produto.'
