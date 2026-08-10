[CmdletBinding()]
param(
  [Parameter(Mandatory = $true)]
  [string]$CapturePath,
  [string]$EvidencePath = ''
)

$ErrorActionPreference = 'Stop'
$resolved = (Resolve-Path -LiteralPath $CapturePath -ErrorAction Stop).Path
$clipboard = (Get-Clipboard -Raw -ErrorAction Stop).Trim()
$expectedClipboard = '"' + $resolved + '"'
if ($clipboard -ne $expectedClipboard) {
  throw 'O clipboard não contém exatamente o path produzido pelo Aioson Capture, absoluto e entre aspas.'
}
if (-not (Test-Path -LiteralPath $resolved -PathType Leaf)) {
  throw 'PowerShell não leu o PNG copiado pelo aplicativo.'
}

$cmd = Get-Command cmd.exe -ErrorAction Stop
& $cmd.Source /d /c "if exist `"$resolved`" (exit /b 0) else (exit /b 1)"
if ($LASTEXITCODE -ne 0) {
  throw 'CMD não leu o PNG copiado pelo aplicativo.'
}

$bashCandidates = @(
  (Join-Path $env:ProgramFiles 'Git\bin\bash.exe'),
  (Join-Path $env:LOCALAPPDATA 'Programs\Git\bin\bash.exe')
)
$bashPath = $bashCandidates | Where-Object { Test-Path -LiteralPath $_ -PathType Leaf } | Select-Object -First 1
if ($null -eq $bashPath) {
  throw 'Git Bash não está instalado; a matriz obrigatória não pode ser declarada completa.'
}
$env:AIOSON_CAPTURE_GIT_PATH = $resolved.Replace('\', '/')
try {
  & $bashPath -lc 'test -f "$AIOSON_CAPTURE_GIT_PATH"'
  if ($LASTEXITCODE -ne 0) {
    throw 'Git Bash não leu o PNG copiado pelo aplicativo.'
  }
}
finally {
  Remove-Item Env:AIOSON_CAPTURE_GIT_PATH -ErrorAction SilentlyContinue
}

$windowsTerminal = Get-Command wt.exe -ErrorAction SilentlyContinue
if ($null -eq $windowsTerminal) {
  throw 'Windows Terminal não está instalado; a matriz obrigatória não pode ser declarada completa.'
}
$resultPath = Join-Path ([System.IO.Path]::GetTempPath()) ("aioson-wt-{0}.ok" -f [guid]::NewGuid().ToString('N'))
try {
  # Windows Terminal may reuse an already-running server whose environment predates
  # this probe. Pass a self-contained encoded command so the real copied path is
  # checked inside the terminal host without relying on inherited variables.
  $escapedCapturePath = $resolved.Replace("'", "''")
  $escapedResultPath = $resultPath.Replace("'", "''")
  $terminalCommand = "if (Test-Path -LiteralPath '$escapedCapturePath' -PathType Leaf) { [System.IO.File]::WriteAllText('$escapedResultPath', 'ok', [System.Text.Encoding]::ASCII) }"
  $encodedTerminalCommand = [Convert]::ToBase64String([Text.Encoding]::Unicode.GetBytes($terminalCommand))
  Start-Process -FilePath $windowsTerminal.Source -ArgumentList @(
    '-w', 'aioson-path-matrix',
    # Start-Process joins ArgumentList into one command line. A spaced title is
    # split again by wt.exe and prevents the requested shell from starting.
    'new-tab',
    'powershell.exe', '-NoLogo', '-NoProfile', '-NonInteractive', '-EncodedCommand', $encodedTerminalCommand
  ) -WindowStyle Hidden | Out-Null
  $deadline = [DateTime]::UtcNow.AddSeconds(10)
  while (-not (Test-Path -LiteralPath $resultPath -PathType Leaf) -and [DateTime]::UtcNow -lt $deadline) {
    Start-Sleep -Milliseconds 100
  }
  if (-not (Test-Path -LiteralPath $resultPath -PathType Leaf)) {
    throw 'Windows Terminal não confirmou o acesso ao PNG copiado pelo aplicativo.'
  }
}
finally {
  if (Test-Path -LiteralPath $resultPath) {
    Remove-Item -LiteralPath $resultPath -Force
  }
}

$result = [pscustomobject]@{
  CapturePath = $resolved
  ClipboardExact = $true
  PowerShell = $true
  Cmd = $true
  WindowsTerminal = $true
  GitBash = $true
}
if (-not [string]::IsNullOrWhiteSpace($EvidencePath)) {
  $parent = Split-Path -Parent $EvidencePath
  if (-not [string]::IsNullOrWhiteSpace($parent)) {
    [System.IO.Directory]::CreateDirectory($parent) | Out-Null
  }
  $result | ConvertTo-Json | Set-Content -LiteralPath $EvidencePath -Encoding utf8
}
$result
