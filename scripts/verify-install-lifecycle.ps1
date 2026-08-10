[CmdletBinding()]
param(
  [string]$InstallerPath,
  [string]$UpgradeInstallerPath = '',
  [switch]$Execute,
  [string]$DisposableVmConfirmation = ''
)

$ErrorActionPreference = 'Stop'
$projectRoot = Split-Path -Parent $PSScriptRoot
$config = Get-Content -LiteralPath (Join-Path $projectRoot 'src-tauri\tauri.conf.json') -Raw | ConvertFrom-Json

if ($config.bundle.targets -notcontains 'nsis') {
  throw 'O target NSIS não está configurado.'
}
if ($config.bundle.windows.nsis.installMode -ne 'currentUser') {
  throw 'O instalador precisa usar installMode=currentUser.'
}
if ([string]::IsNullOrWhiteSpace($InstallerPath)) {
  $bundleName = "$($config.productName)_$($config.version)_x64-setup.exe"
  $InstallerPath = Join-Path $projectRoot (Join-Path 'src-tauri\target\release\bundle\nsis' $bundleName)
}
if (-not (Test-Path -LiteralPath $InstallerPath -PathType Leaf)) {
  throw 'O bundle NSIS release não existe. Gere-o serialmente antes deste gate.'
}
$installer = (Resolve-Path -LiteralPath $InstallerPath).Path
$installerBytes = [System.IO.File]::ReadAllBytes($installer)
if ($installerBytes.Length -lt 2 -or $installerBytes[0] -ne 0x4d -or $installerBytes[1] -ne 0x5a) {
  throw 'O bundle informado não possui cabeçalho PE válido.'
}
if (-not $Execute) {
  [pscustomobject]@{
    Configuration = 'PASS'
    InstallMode = 'currentUser'
    Installer = $installer
    InstallerBytes = $installerBytes.Length
    Executed = $false
    RequiredConfirmation = 'DISPOSABLE-WINDOWS-VM'
  }
  exit 0
}
if ($DisposableVmConfirmation -ne 'DISPOSABLE-WINDOWS-VM') {
  throw 'O lifecycle altera instalação e desinstala o app. Execute somente numa VM descartável com -DisposableVmConfirmation DISPOSABLE-WINDOWS-VM.'
}
$upgradeInstaller = if ([string]::IsNullOrWhiteSpace($UpgradeInstallerPath)) {
  $installer
} else {
  (Resolve-Path -LiteralPath $UpgradeInstallerPath).Path
}

function Get-AiosonUninstallEntry {
  Get-ChildItem 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall' -ErrorAction SilentlyContinue |
    Get-ItemProperty -ErrorAction SilentlyContinue |
    Where-Object { $_.DisplayName -eq 'Aioson Capture' } |
    Select-Object -First 1
}

if ($null -ne (Get-AiosonUninstallEntry)) {
  throw 'Já existe uma instalação do Aioson Capture neste usuário. Use uma VM limpa para não tocar em dados reais.'
}

$appData = Join-Path $env:LOCALAPPDATA 'com.aioson.capture'
$permanentRoot = Join-Path ([Environment]::GetFolderPath('MyDocuments')) 'Aioson Capture QA'
$preferencesSentinel = Join-Path $appData 'qa-preferences-preserved.txt'
$managedSentinel = Join-Path $appData 'captures\qa-managed-preserved.png'
$permanentSentinel = Join-Path $permanentRoot 'qa-permanent-preserved.png'

$installProcess = Start-Process -FilePath $installer -ArgumentList '/S' -WindowStyle Hidden -Wait -PassThru
if ($installProcess.ExitCode -ne 0) {
  throw "A instalação limpa falhou com exit code $($installProcess.ExitCode)."
}
$entry = Get-AiosonUninstallEntry
if ($null -eq $entry) {
  throw 'A instalação não registrou a entrada per-user esperada.'
}
$installedExe = Join-Path $entry.InstallLocation 'aioson-capture.exe'
if (-not (Test-Path -LiteralPath $installedExe -PathType Leaf)) {
  throw 'O executável instalado não foi localizado.'
}

$app = Start-Process -FilePath $installedExe -WindowStyle Hidden -PassThru
try {
  if (-not $app.WaitForInputIdle(10000)) {
    throw 'A primeira execução não ficou pronta para entrada dentro de 10 s.'
  }
  Start-Sleep -Milliseconds 500
  $running = @(Get-Process -Name 'aioson-capture' -ErrorAction SilentlyContinue)
  if ($running.Count -ne 1) {
    throw "A primeira execução deveria manter exatamente um processo; encontrados $($running.Count)."
  }
}
finally {
  if (-not $app.HasExited) {
    Stop-Process -Id $app.Id -Force
    $app.WaitForExit()
  }
}

[System.IO.Directory]::CreateDirectory((Split-Path -Parent $preferencesSentinel)) | Out-Null
[System.IO.Directory]::CreateDirectory((Split-Path -Parent $managedSentinel)) | Out-Null
[System.IO.Directory]::CreateDirectory((Split-Path -Parent $permanentSentinel)) | Out-Null
[System.IO.File]::WriteAllText($preferencesSentinel, 'preferences')
[System.IO.File]::WriteAllBytes($managedSentinel, [byte[]](0x89,0x50,0x4e,0x47,0x0d,0x0a,0x1a,0x0a))
[System.IO.File]::WriteAllBytes($permanentSentinel, [byte[]](0x89,0x50,0x4e,0x47,0x0d,0x0a,0x1a,0x0a))

$upgradeProcess = Start-Process -FilePath $upgradeInstaller -ArgumentList '/S' -WindowStyle Hidden -Wait -PassThru
if ($upgradeProcess.ExitCode -ne 0) {
  throw "O upgrade falhou com exit code $($upgradeProcess.ExitCode)."
}
foreach ($sentinel in @($preferencesSentinel, $managedSentinel, $permanentSentinel)) {
  if (-not (Test-Path -LiteralPath $sentinel -PathType Leaf)) {
    throw "O upgrade removeu estado que deveria ser preservado: $sentinel"
  }
}

$entry = Get-AiosonUninstallEntry
if ($null -eq $entry -or [string]::IsNullOrWhiteSpace($entry.UninstallString)) {
  throw 'O upgrade removeu a entrada de desinstalação.'
}
$uninstallMatch = [regex]::Match($entry.UninstallString, '^\s*"(?<exe>[^"]+)"|^\s*(?<exe>\S+\.exe)')
if (-not $uninstallMatch.Success) {
  throw 'A entrada de desinstalação não contém um executável válido.'
}
$uninstaller = $uninstallMatch.Groups['exe'].Value
if (-not (Test-Path -LiteralPath $uninstaller -PathType Leaf)) {
  throw 'O desinstalador registrado não existe.'
}
$uninstallProcess = Start-Process -FilePath $uninstaller -ArgumentList '/S' -WindowStyle Hidden -Wait -PassThru
if ($uninstallProcess.ExitCode -ne 0) {
  throw "A desinstalação falhou com exit code $($uninstallProcess.ExitCode)."
}
if (Test-Path -LiteralPath $installedExe -PathType Leaf) {
  throw 'O executável permaneceu após a desinstalação.'
}
if (-not (Test-Path -LiteralPath $permanentSentinel -PathType Leaf)) {
  throw 'A desinstalação removeu a cópia permanente sem consentimento.'
}

[pscustomobject]@{
  CleanInstall = $true
  FirstRunSingleInstance = $true
  UpgradePreservedPreferences = (Test-Path -LiteralPath $preferencesSentinel)
  UpgradePreservedManagedAsset = (Test-Path -LiteralPath $managedSentinel)
  UninstallRemovedApplication = $true
  UninstallPreservedPermanentAsset = $true
  Installer = $installer
  UpgradeInstaller = $upgradeInstaller
}
