[CmdletBinding()]
param(
    [ValidateSet('resident', 'screenshot', 'benchmark', 'sequence', 'sequence-30s', 'adjustable')]
    [string]$Scenario = 'resident',
    [string]$StartBinary = '',
    [string]$CapturePath = '',
    [ValidateRange(1, 100)]
    [int]$Samples = 30,
    [ValidateRange(0, 10)]
    [int]$WarmupSamples = 3,
    [ValidateRange(0, 100)]
    [int]$ColdSamples = 0,
    [int]$RegionLeft = 220,
    [int]$RegionTop = 180,
    [int]$RegionRight = 860,
    [int]$RegionBottom = 540,
    [string]$CatalogRoot = '',
    [string]$EvidencePath = ''
)

$ErrorActionPreference = 'Stop'
$requestedScenario = $Scenario
if ($Scenario -eq 'sequence-30s') { $Scenario = 'sequence' }
$appDataRoot = Join-Path $env:LOCALAPPDATA 'com.aioson.capture'
$processes = @(Get-Process -Name 'aioson-capture' -ErrorAction SilentlyContinue)
$expectedBinary = ''
if (-not [string]::IsNullOrWhiteSpace($StartBinary)) {
    # Sobe o build indicado quando nenhum Aioson Capture está rodando e exige
    # que o processo verificado seja exatamente esse build.
    $expectedBinary = (Resolve-Path -LiteralPath $StartBinary).Path
    if ($processes.Count -eq 0) {
        Start-Process -FilePath $expectedBinary -WindowStyle Hidden | Out-Null
        $launchDeadline = [DateTime]::UtcNow.AddSeconds(20)
        do {
            Start-Sleep -Milliseconds 100
            $processes = @(Get-Process -Name 'aioson-capture' -ErrorAction SilentlyContinue)
        } while ($processes.Count -eq 0 -and [DateTime]::UtcNow -lt $launchDeadline)
    }
}
if ($processes.Count -ne 1) {
    throw "Esperado exatamente um processo Aioson Capture; encontrados: $($processes.Count)."
}
$process = $processes[0]
if ($expectedBinary -ne '') {
    # Logo após o Start-Process o Windows ainda não expõe o módulo principal.
    $pathDeadline = [DateTime]::UtcNow.AddSeconds(10)
    while ([string]::IsNullOrWhiteSpace($process.Path) -and [DateTime]::UtcNow -lt $pathDeadline) {
        Start-Sleep -Milliseconds 100
        $process.Refresh()
    }
}
if ($expectedBinary -ne '' -and $process.Path -ne $expectedBinary) {
    throw "O processo em execução é '$($process.Path)', não o build esperado '$expectedBinary'."
}
$selectionWindowTitle = 'Selecionar regi' + [char]0x00E3 + 'o'

if (-not ('AiosonRuntimeProbe' -as [type])) {
    Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;
using System.Text;

public sealed class AiosonWindowSnapshot {
    public IntPtr Handle { get; set; }
    public string Title { get; set; }
    public int Width { get; set; }
    public int Height { get; set; }
}

public static class AiosonRuntimeProbe {
    private delegate bool EnumWindowsProc(IntPtr hWnd, IntPtr lParam);
    [StructLayout(LayoutKind.Sequential)]
    private struct RECT { public int Left, Top, Right, Bottom; }

    [DllImport("user32.dll")] private static extern bool EnumWindows(EnumWindowsProc callback, IntPtr lParam);
    [DllImport("user32.dll")] private static extern bool IsWindowVisible(IntPtr hWnd);
    [DllImport("user32.dll")] private static extern uint GetWindowThreadProcessId(IntPtr hWnd, out uint processId);
    [DllImport("user32.dll", CharSet = CharSet.Unicode)] private static extern int GetWindowText(IntPtr hWnd, StringBuilder text, int count);
    [DllImport("user32.dll")] private static extern bool GetWindowRect(IntPtr hWnd, out RECT rect);
    [DllImport("user32.dll")] private static extern void keybd_event(byte key, byte scan, uint flags, UIntPtr extra);
    [DllImport("user32.dll")] private static extern bool SetCursorPos(int x, int y);
    [DllImport("user32.dll")] private static extern void mouse_event(uint flags, uint dx, uint dy, uint data, UIntPtr extra);
    [DllImport("user32.dll", SetLastError = true)] private static extern bool RegisterHotKey(IntPtr window, int id, uint modifiers, uint key);
    [DllImport("user32.dll", SetLastError = true)] private static extern bool UnregisterHotKey(IntPtr window, int id);
    [DllImport("user32.dll")] private static extern bool IsClipboardFormatAvailable(uint format);

    [DllImport("user32.dll")] private static extern bool SetProcessDPIAware();

    // Coordenadas do cursor em pixels físicos, as mesmas do PNG gerado.
    public static void UsePhysicalPixels() { SetProcessDPIAware(); }

    // CF_DIB: a imagem que Paint e chats leem do clipboard.
    public static bool ClipboardHasBitmap() { return IsClipboardFormatAvailable(8); }

    public static AiosonWindowSnapshot FindWindow(int processId, string title, int minWidth, int maxWidth, int minHeight, int maxHeight) {
        AiosonWindowSnapshot found = null;
        EnumWindows((handle, _) => {
            if (!IsWindowVisible(handle)) return true;
            uint owner;
            GetWindowThreadProcessId(handle, out owner);
            if (owner != (uint)processId) return true;
            var text = new StringBuilder(512);
            GetWindowText(handle, text, text.Capacity);
            if (!string.Equals(text.ToString(), title, StringComparison.Ordinal)) return true;
            RECT rect;
            if (!GetWindowRect(handle, out rect)) return true;
            int width = rect.Right - rect.Left;
            int height = rect.Bottom - rect.Top;
            if (width < minWidth || width > maxWidth || height < minHeight || height > maxHeight) return true;
            found = new AiosonWindowSnapshot { Handle = handle, Title = text.ToString(), Width = width, Height = height };
            return false;
        }, IntPtr.Zero);
        return found;
    }

    public static bool HasOwnedWindow(int processId, string title) {
        bool found = false;
        EnumWindows((handle, _) => {
            uint owner;
            GetWindowThreadProcessId(handle, out owner);
            if (owner != (uint)processId) return true;
            var text = new StringBuilder(512);
            GetWindowText(handle, text, text.Capacity);
            if (!string.Equals(text.ToString(), title, StringComparison.Ordinal)) return true;
            found = true;
            return false;
        }, IntPtr.Zero);
        return found;
    }

    public static bool IsCtrlShiftHotkeyOccupied(uint key) {
        return IsHotkeyOccupied(0x0002 | 0x0004, key);
    }

    public static bool IsHotkeyOccupied(uint modifiers, uint key) {
        const int probeId = 0x5A17;
        bool registered = RegisterHotKey(IntPtr.Zero, probeId, modifiers, key);
        if (!registered) return true;
        if (!UnregisterHotKey(IntPtr.Zero, probeId)) {
            throw new InvalidOperationException("O probe não conseguiu liberar o hotkey temporário.");
        }
        return false;
    }

    private static void Down(byte key) { keybd_event(key, 0, 0, UIntPtr.Zero); }
    private static void Up(byte key) { keybd_event(key, 0, 2, UIntPtr.Zero); }
    public static void SendCtrlShift(byte key) {
        Down(0x11); Down(0x10); Down(key); Up(key); Up(0x10); Up(0x11);
    }
    public static void SendCtrl(byte key) { Down(0x11); Down(key); Up(key); Up(0x11); }
    public static void SendEscape() { Down(0x1B); Up(0x1B); }
    public static void SendKey(byte key) { Down(key); Up(key); }
    public static void SendChord(byte[] modifiers, byte key) {
        foreach (var modifier in modifiers) Down(modifier);
        Down(key); Up(key);
        for (int index = modifiers.Length - 1; index >= 0; index--) Up(modifiers[index]);
    }
    public static void MoveCursor(int x, int y) { SetCursorPos(x, y); }
    public static void BeginDrag(int x, int y) {
        SetCursorPos(x, y);
        mouse_event(0x0002, 0, 0, 0, UIntPtr.Zero);
    }
    public static void MoveDrag(int x, int y) { SetCursorPos(x, y); }
    public static void EndDrag() { mouse_event(0x0004, 0, 0, 0, UIntPtr.Zero); }
    public static void Click(int x, int y) { BeginDrag(x, y); EndDrag(); }
}
'@
}

function Wait-AiosonWindow {
    param(
        [string]$Title,
        [int]$MinWidth,
        [int]$MaxWidth,
        [int]$MinHeight,
        [int]$MaxHeight,
        [int]$TimeoutMs = 5000
    )
    $deadline = [DateTime]::UtcNow.AddMilliseconds($TimeoutMs)
    do {
        $window = [AiosonRuntimeProbe]::FindWindow(
            $process.Id, $Title, $MinWidth, $MaxWidth, $MinHeight, $MaxHeight
        )
        if ($null -ne $window) { return $window }
        Start-Sleep -Milliseconds 5
    } while ([DateTime]::UtcNow -lt $deadline)
    throw "A janela '$Title' não apareceu em até $TimeoutMs ms."
}

function Wait-AiosonWindowHidden {
    param([string]$Title, [int]$MinWidth, [int]$MaxWidth, [int]$MinHeight, [int]$MaxHeight)
    $deadline = [DateTime]::UtcNow.AddSeconds(3)
    do {
        $window = [AiosonRuntimeProbe]::FindWindow(
            $process.Id, $Title, $MinWidth, $MaxWidth, $MinHeight, $MaxHeight
        )
        if ($null -eq $window) { return }
        Start-Sleep -Milliseconds 10
    } while ([DateTime]::UtcNow -lt $deadline)
    throw "A janela '$Title' não fechou após Escape."
}

function Get-Percentile95([double[]]$Values) {
    $sorted = @($Values | Sort-Object)
    $index = [Math]::Max(0, [Math]::Ceiling($sorted.Count * 0.95) - 1)
    return [Math]::Round($sorted[$index], 2)
}

function Test-PngVisualContent([string]$Path) {
    $resolved = (Resolve-Path -LiteralPath $Path).Path
    if (-not [System.IO.Path]::IsPathRooted($resolved)) { throw 'O path da captura não é absoluto.' }
    $bytes = [System.IO.File]::ReadAllBytes($resolved)
    $signature = [byte[]](0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A)
    if ($bytes.Length -lt $signature.Length) { throw 'O arquivo está vazio ou incompleto.' }
    for ($index = 0; $index -lt $signature.Length; $index++) {
        if ($bytes[$index] -ne $signature[$index]) { throw 'O arquivo não possui assinatura PNG válida.' }
    }
    Add-Type -AssemblyName System.Drawing
    $bitmap = [System.Drawing.Bitmap]::FromFile($resolved)
    try {
        $brightest = 0
        $stepX = [Math]::Max(1, [int]($bitmap.Width / 24))
        $stepY = [Math]::Max(1, [int]($bitmap.Height / 24))
        for ($y = 0; $y -lt $bitmap.Height; $y += $stepY) {
            for ($x = 0; $x -lt $bitmap.Width; $x += $stepX) {
                $pixel = $bitmap.GetPixel($x, $y)
                $brightest = [Math]::Max($brightest, [Math]::Max($pixel.R, [Math]::Max($pixel.G, $pixel.B)))
            }
        }
        if ($brightest -le 8) { throw 'A captura está completamente preta ou sem conteúdo visual verificável.' }
    }
    finally { $bitmap.Dispose() }
    return $resolved
}

function Test-CaptureFile([string]$Path) {
    $resolved = Test-PngVisualContent $Path
    $expected = '"' + $resolved + '"'
    if ((Get-Clipboard -Raw -ErrorAction Stop).Trim() -ne $expected) {
        throw 'O clipboard não contém o path absoluto entre aspas.'
    }
    return $resolved
}

function Read-LatestSnapshot([string]$Directory, [string]$Prefix) {
    if (-not (Test-Path -LiteralPath $Directory -PathType Container)) { return $null }
    foreach ($snapshot in Get-ChildItem -LiteralPath $Directory -Filter "$Prefix-*.json" | Sort-Object Name -Descending) {
        try { return Get-Content -LiteralPath $snapshot.FullName -Raw | ConvertFrom-Json } catch { }
    }
    return $null
}

# Converte o acelerador salvo pelo app (ex.: "Ctrl+Space", "CommandOrControl+Shift+4")
# nas teclas virtuais do Win32 e nos modificadores do RegisterHotKey.
function ConvertTo-HotkeyChord([string]$Accelerator) {
    $modifierFlags = [uint32]0
    $modifierKeys = [System.Collections.Generic.List[byte]]::new()
    $key = $null
    foreach ($rawPart in $Accelerator.Split('+')) {
        $part = $rawPart.Trim()
        if ($part -match '^(Ctrl|Control|CommandOrControl|CmdOrCtrl)$') {
            $modifierFlags = $modifierFlags -bor 0x2; $modifierKeys.Add(0x11)
        } elseif ($part -eq 'Shift') {
            $modifierFlags = $modifierFlags -bor 0x4; $modifierKeys.Add(0x10)
        } elseif ($part -match '^(Alt|Option)$') {
            $modifierFlags = $modifierFlags -bor 0x1; $modifierKeys.Add(0x12)
        } elseif ($part -match '^(Super|Meta|Win)$') {
            $modifierFlags = $modifierFlags -bor 0x8; $modifierKeys.Add(0x5B)
        } elseif ($part -match '^[A-Za-z0-9]$') {
            $key = [byte][char]$part.ToUpperInvariant()
        } elseif ($part -eq 'Space') {
            $key = [byte]0x20
        } elseif ($part -eq 'PrintScreen') {
            $key = [byte]0x2C
        } elseif ($part -match '^F([1-9]|1[0-9]|2[0-4])$') {
            $key = [byte](0x6F + [int]$part.Substring(1))
        } else {
            throw "Tecla do atalho sem suporte no probe: '$part' em '$Accelerator'."
        }
    }
    if ($null -eq $key) { throw "O atalho '$Accelerator' não tem tecla principal." }
    return [pscustomobject]@{
        Accelerator = $Accelerator
        Flags = $modifierFlags
        Modifiers = [byte[]]$modifierKeys.ToArray()
        Key = $key
    }
}

function Get-ScreenshotChord {
    $hotkeys = Read-LatestSnapshot (Join-Path $appDataRoot 'settings\hotkeys') 'hotkeys'
    $accelerator = 'Ctrl+Shift+4'
    if ($null -ne $hotkeys -and $hotkeys.screenshot) { $accelerator = [string]$hotkeys.screenshot }
    return ConvertTo-HotkeyChord $accelerator
}

function Get-CaptureDirectory {
    $storage = Read-LatestSnapshot (Join-Path $appDataRoot 'settings\storage') 'storage'
    if ($null -ne $storage -and $storage.captureDirectory) { return [string]$storage.captureDirectory }
    return Join-Path $appDataRoot 'captures'
}

function Get-CapturePngNames([string]$Directory) {
    if (-not (Test-Path -LiteralPath $Directory -PathType Container)) { return @() }
    return @(Get-ChildItem -LiteralPath $Directory -Filter '*.png' -File | ForEach-Object Name)
}

function Get-CatalogItems {
    $catalog = Read-LatestSnapshot (Join-Path $appDataRoot 'catalog') 'catalog'
    if ($null -eq $catalog) { return @() }
    return @($catalog.items)
}

# Abre o modo print pelo atalho configurado e arrasta a região do smoke.
function Invoke-MarkedRegion($Chord) {
    [AiosonRuntimeProbe]::MoveCursor($RegionLeft, $RegionTop)
    Start-Sleep -Milliseconds 150
    [AiosonRuntimeProbe]::SendChord($Chord.Modifiers, $Chord.Key)
    $null = Wait-AiosonWindow $selectionWindowTitle 100 20000 100 20000 8000
    Start-Sleep -Milliseconds 400
    [AiosonRuntimeProbe]::BeginDrag($RegionLeft, $RegionTop)
    Start-Sleep -Milliseconds 60
    foreach ($step in 1..10) {
        Start-Sleep -Milliseconds 20
        [AiosonRuntimeProbe]::MoveDrag(
            [int]($RegionLeft + ($RegionRight - $RegionLeft) * $step / 10),
            [int]($RegionTop + ($RegionBottom - $RegionTop) * $step / 10))
    }
    [AiosonRuntimeProbe]::EndDrag()
    Start-Sleep -Milliseconds 700
}

# Lê pela UI Automation os botões da barra da região marcada e se estão habilitados.
function Get-OverlayActions {
    Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes
    $automation = [System.Windows.Automation.AutomationElement]
    $condition = [System.Windows.Automation.AndCondition]::new(
        [System.Windows.Automation.PropertyCondition]::new($automation::ProcessIdProperty, $process.Id),
        [System.Windows.Automation.PropertyCondition]::new($automation::NameProperty, $selectionWindowTitle))
    $window = $automation::RootElement.FindFirst([System.Windows.Automation.TreeScope]::Children, $condition)
    if ($null -eq $window) { throw 'O overlay de seleção não está acessível pela UI Automation.' }
    $actions = [ordered]@{}
    $buttonType = [System.Windows.Automation.ControlType]::Button
    $elements = $window.FindAll(
        [System.Windows.Automation.TreeScope]::Descendants,
        [System.Windows.Automation.Condition]::TrueCondition)
    foreach ($element in $elements) {
        if ($element.Current.ControlType -ne $buttonType) { continue }
        foreach ($label in 'Copiar', 'Salvar', 'Cancelar') {
            if ($element.Current.Name.StartsWith($label)) { $actions[$label] = $element.Current.IsEnabled }
        }
    }
    return $actions
}

function Assert-NoNewCapture([string[]]$PngBefore, [string[]]$IdsBefore, [string]$Step) {
    $newPngs = @(Get-CapturePngNames $captureDirectory | Where-Object { $PngBefore -notcontains $_ })
    if ($newPngs.Count -ne 0) { throw "$Step gravou PNG sem Copiar ou Salvar: $($newPngs -join ', ')" }
    $newItems = @(Get-CatalogItems | Where-Object { $IdsBefore -notcontains $_.id })
    if ($newItems.Count -ne 0) { throw "$Step criou item no histórico sem Copiar ou Salvar." }
}

function Wait-NewScreenshotItem([string[]]$IdsBefore, [string]$Step) {
    $deadline = [DateTime]::UtcNow.AddSeconds(8)
    do {
        $items = @(Get-CatalogItems | Where-Object { $_.kind -eq 'screenshot' -and $IdsBefore -notcontains $_.id })
        if ($items.Count -eq 1) { return $items[0] }
        Start-Sleep -Milliseconds 100
    } while ([DateTime]::UtcNow -lt $deadline)
    throw "$Step não criou exatamente um item de screenshot no histórico."
}

$result = [ordered]@{
    Scenario = $requestedScenario
    ProcessId = $process.Id
    BinaryPath = $process.Path
    SingleInstance = $true
    Timestamp = [DateTime]::UtcNow.ToString('o')
}

if ($Scenario -eq 'screenshot') {
    if ([string]::IsNullOrWhiteSpace($CapturePath)) { throw 'Informe -CapturePath para verificar o cenário screenshot.' }
    $result.CapturePath = Test-CaptureFile $CapturePath
    $result.CaptureVerified = $true
    $result.VisualContentVerified = $true
}

if ($Scenario -eq 'sequence') {
    if ($RegionRight -le $RegionLeft -or $RegionBottom -le $RegionTop) {
        throw 'A região do smoke de sequência é inválida.'
    }
    if ([string]::IsNullOrWhiteSpace($CatalogRoot)) {
        $CatalogRoot = Join-Path $env:LOCALAPPDATA 'com.aioson.capture\catalog'
    }
    $beforeIds = @()
    if (Test-Path -LiteralPath $CatalogRoot -PathType Container) {
        foreach ($snapshot in Get-ChildItem -LiteralPath $CatalogRoot -Filter 'catalog-*.json' | Sort-Object Name -Descending) {
            try {
                $beforeIds = @((Get-Content -LiteralPath $snapshot.FullName -Raw | ConvertFrom-Json).items | ForEach-Object id)
                break
            } catch { }
        }
    }

    [AiosonRuntimeProbe]::MoveCursor($RegionLeft, $RegionTop)
    [AiosonRuntimeProbe]::SendCtrlShift(0x35)
    Wait-AiosonWindow $selectionWindowTitle 100 20000 100 20000 | Out-Null
    [AiosonRuntimeProbe]::BeginDrag($RegionLeft, $RegionTop)
    Start-Sleep -Milliseconds 20
    [AiosonRuntimeProbe]::MoveDrag($RegionRight, $RegionBottom)
    $timer = [System.Diagnostics.Stopwatch]::StartNew()
    [AiosonRuntimeProbe]::EndDrag()
    Wait-AiosonWindow 'Aioson Capture' 500 20000 500 20000 35000 | Out-Null
    $timer.Stop()

    $catalog = $null
    foreach ($snapshot in Get-ChildItem -LiteralPath $CatalogRoot -Filter 'catalog-*.json' | Sort-Object Name -Descending) {
        try {
            $candidate = Get-Content -LiteralPath $snapshot.FullName -Raw | ConvertFrom-Json
            if ($candidate.version -eq 1) { $catalog = $candidate; break }
        } catch { }
    }
    if ($null -eq $catalog) { throw 'A sequência terminou sem snapshot de catálogo legível.' }
    $sequence = @($catalog.items | Where-Object {
        $_.kind -eq 'sequence' -and $beforeIds -notcontains $_.id
    } | Sort-Object createdAtMs -Descending | Select-Object -First 1)
    if ($sequence.Count -ne 1) { throw 'A sessão real não criou exatamente um item de sequência novo.' }
    $frames = @($sequence[0].frames)
    if ($frames.Count -lt 1 -or $frames.Count -gt 30) {
        throw "A sessão criou $($frames.Count) frames; esperado entre 1 e 30."
    }
    $offsets = @($frames | ForEach-Object { [uint64]$_.offsetMs })
    if (($offsets | Measure-Object -Maximum).Maximum -ge 30000) {
        throw 'A sequência contém frame agendado fora da janela estrita de 30 s.'
    }
    if ($null -ne $sequence[0].sequence -and [uint64]$sequence[0].sequence.durationMs -gt 30000) {
        throw 'A duração persistida da sequência excedeu 30 s.'
    }
    foreach ($frame in $frames) {
        $framePath = [string]$frame.asset.path
        if (-not (Test-Path -LiteralPath $framePath -PathType Leaf)) {
            throw "Frame ausente após a sessão: $framePath"
        }
        $header = [byte[]]::new(8)
        $stream = [System.IO.File]::OpenRead($framePath)
        try { $read = $stream.Read($header, 0, $header.Length) }
        finally { $stream.Dispose() }
        if ($read -ne 8 -or $header[0] -ne 0x89 -or $header[1] -ne 0x50) {
            throw "Frame incompleto ou inválido: $framePath"
        }
        $null = Test-PngVisualContent $framePath
    }
    $frameDirectory = Split-Path -Parent ([string]$frames[0].asset.path)
    $videoResidues = @(Get-ChildItem -LiteralPath $frameDirectory -File -ErrorAction Stop | Where-Object {
        $_.Extension -in @('.mp4', '.webm', '.mkv', '.avi', '.wav', '.mp3')
    })
    if ($videoResidues.Count -ne 0) { throw 'A sequência criou vídeo ou áudio fora do escopo do V1.' }
    if ($timer.Elapsed.TotalMilliseconds -gt 30000) {
        throw "A sessão real excedeu 30 s: $([Math]::Round($timer.Elapsed.TotalMilliseconds, 2)) ms."
    }
    $result.DurationMs = [Math]::Round($timer.Elapsed.TotalMilliseconds, 2)
    $result.FrameCount = $frames.Count
    $result.MaximumOffsetMs = ($offsets | Measure-Object -Maximum).Maximum
    $result.PersistedDurationMs = $sequence[0].sequence.durationMs
    $result.NoVideoOrAudio = $true
    $result.VisualFramesVerified = $frames.Count
    $result.CatalogItemId = $sequence[0].id
    [AiosonRuntimeProbe]::SendEscape()
}

if ($Scenario -eq 'benchmark') {
    if ($RegionRight -le $RegionLeft -or $RegionBottom -le $RegionTop) {
        throw 'A região do benchmark é inválida.'
    }
    [AiosonRuntimeProbe]::MoveCursor($RegionLeft, $RegionTop)
    for ($index = 0; $index -lt $WarmupSamples; $index++) {
        [AiosonRuntimeProbe]::SendCtrlShift(0x34)
        Wait-AiosonWindow $selectionWindowTitle 100 20000 100 20000 | Out-Null
        [AiosonRuntimeProbe]::SendEscape()
        Wait-AiosonWindowHidden $selectionWindowTitle 100 20000 100 20000
    }

    $overlaySamples = [System.Collections.Generic.List[double]]::new()
    for ($index = 0; $index -lt $Samples; $index++) {
        [AiosonRuntimeProbe]::MoveCursor($RegionLeft, $RegionTop)
        $timer = [System.Diagnostics.Stopwatch]::StartNew()
        [AiosonRuntimeProbe]::SendCtrlShift(0x34)
        Wait-AiosonWindow $selectionWindowTitle 100 20000 100 20000 | Out-Null
        $timer.Stop()
        $overlaySamples.Add($timer.Elapsed.TotalMilliseconds)
        [AiosonRuntimeProbe]::SendEscape()
        Wait-AiosonWindowHidden $selectionWindowTitle 100 20000 100 20000
    }

    $previewSamples = [System.Collections.Generic.List[double]]::new()
    for ($index = 0; $index -lt $Samples; $index++) {
        [AiosonRuntimeProbe]::MoveCursor($RegionLeft, $RegionTop)
        [AiosonRuntimeProbe]::SendCtrlShift(0x34)
        Wait-AiosonWindow $selectionWindowTitle 100 20000 100 20000 | Out-Null
        [AiosonRuntimeProbe]::BeginDrag($RegionLeft, $RegionTop)
        Start-Sleep -Milliseconds 20
        [AiosonRuntimeProbe]::MoveDrag($RegionRight, $RegionBottom)
        $timer = [System.Diagnostics.Stopwatch]::StartNew()
        [AiosonRuntimeProbe]::EndDrag()
        Wait-AiosonWindow 'Aioson Capture' 500 20000 500 20000 | Out-Null
        $timer.Stop()
        $previewSamples.Add($timer.Elapsed.TotalMilliseconds)
    }
    [AiosonRuntimeProbe]::SendCtrl(0x43)
    $clipboardDeadline = [DateTime]::UtcNow.AddSeconds(5)
    $copiedPath = ''
    do {
        Start-Sleep -Milliseconds 25
        $clipboardValue = (Get-Clipboard -Raw -ErrorAction SilentlyContinue).Trim()
        if ($clipboardValue.Length -ge 2 -and $clipboardValue.StartsWith('"') -and $clipboardValue.EndsWith('"')) {
            $candidatePath = $clipboardValue.Substring(1, $clipboardValue.Length - 2)
            if (Test-Path -LiteralPath $candidatePath -PathType Leaf) { $copiedPath = $candidatePath }
        }
    } while ([string]::IsNullOrWhiteSpace($copiedPath) -and [DateTime]::UtcNow -lt $clipboardDeadline)
    if ([string]::IsNullOrWhiteSpace($copiedPath)) {
        throw 'Ctrl+C não copiou o path da última captura do benchmark.'
    }
    [AiosonRuntimeProbe]::SendEscape()

    $process.Refresh()
    $overlayP95 = Get-Percentile95 $overlaySamples.ToArray()
    $previewP95 = Get-Percentile95 $previewSamples.ToArray()
    $result.Samples = $Samples
    $result.OverlayWarmMs = $overlaySamples.ToArray()
    $result.OverlayWarmP95Ms = $overlayP95
    $result.PreviewMs = $previewSamples.ToArray()
    $result.PreviewP95Ms = $previewP95
    $result.WorkingSetMB = [Math]::Round($process.WorkingSet64 / 1MB, 2)
    $result.PeakWorkingSetMB = [Math]::Round($process.PeakWorkingSet64 / 1MB, 2)
    $result.TotalCpuSeconds = [Math]::Round($process.TotalProcessorTime.TotalSeconds, 2)
    $result.FinalCopiedPath = $copiedPath
    $result.OverlayBudgetPassed = $overlayP95 -le 150
    $result.PreviewBudgetPassed = $previewP95 -le 500

    if ($ColdSamples -gt 0) {
        $executablePath = $process.Path
        if ([string]::IsNullOrWhiteSpace($executablePath) -or
            [System.IO.Path]::GetFileName($executablePath) -ne 'aioson-capture.exe') {
            throw 'Não foi possível resolver com segurança o executável para o benchmark cold.'
        }
        $coldOverlaySamples = [System.Collections.Generic.List[double]]::new()
        for ($index = 0; $index -lt $ColdSamples; $index++) {
            $previousProcessId = $process.Id
            Stop-Process -Id $previousProcessId -ErrorAction Stop
            Wait-Process -Id $previousProcessId -Timeout 10 -ErrorAction SilentlyContinue
            $releaseDeadline = [DateTime]::UtcNow.AddSeconds(5)
            while ([AiosonRuntimeProbe]::IsCtrlShiftHotkeyOccupied(0x34) -and
                [DateTime]::UtcNow -lt $releaseDeadline) {
                Start-Sleep -Milliseconds 5
            }
            if ([AiosonRuntimeProbe]::IsCtrlShiftHotkeyOccupied(0x34)) {
                throw "O hotkey anterior não foi liberado antes da amostra cold $($index + 1)."
            }

            [AiosonRuntimeProbe]::MoveCursor($RegionLeft, $RegionTop)
            $timer = [System.Diagnostics.Stopwatch]::StartNew()
            $process = Start-Process -FilePath $executablePath -WindowStyle Hidden -PassThru
            $readyDeadline = [DateTime]::UtcNow.AddSeconds(10)
            while (-not [AiosonRuntimeProbe]::IsCtrlShiftHotkeyOccupied(0x34) -and
                [DateTime]::UtcNow -lt $readyDeadline) {
                if ($process.HasExited) {
                    throw "O app encerrou durante a amostra cold $($index + 1)."
                }
                Start-Sleep -Milliseconds 5
            }
            if (-not [AiosonRuntimeProbe]::IsCtrlShiftHotkeyOccupied(0x34)) {
                throw "O hotkey não ficou pronto na amostra cold $($index + 1)."
            }
            # O Win32 confirma que o atalho já pertence ao app; um único trigger
            # evita acumular eventos capazes de reabrir o overlay após Escape.
            [AiosonRuntimeProbe]::SendCtrlShift(0x34)
            try {
                $null = Wait-AiosonWindow $selectionWindowTitle 100 20000 100 20000 5000
            }
            catch {
                throw "O overlay cold não apareceu na amostra $($index + 1): $($_.Exception.Message)"
            }
            $timer.Stop()
            $coldOverlaySamples.Add($timer.Elapsed.TotalMilliseconds)
            [AiosonRuntimeProbe]::SendEscape()
            Wait-AiosonWindowHidden $selectionWindowTitle 100 20000 100 20000
        }
        $process.Refresh()
        $result.ProcessId = $process.Id
        $result.ColdSamples = $ColdSamples
        $result.OverlayColdMs = $coldOverlaySamples.ToArray()
        $result.OverlayColdP95Ms = Get-Percentile95 $coldOverlaySamples.ToArray()
        $result.ColdFinalWorkingSetMB = [Math]::Round($process.WorkingSet64 / 1MB, 2)
    }

    if ($overlayP95 -gt 150) { throw "p95 do overlay foi $overlayP95 ms; orçamento máximo: 150 ms." }
    if ($previewP95 -gt 500) { throw "p95 do preview foi $previewP95 ms; orçamento máximo: 500 ms." }
}

if ($Scenario -eq 'adjustable') {
    if ($RegionRight - $RegionLeft -lt 40 -or $RegionBottom - $RegionTop -lt 40) {
        throw 'A região do smoke ajustável precisa de pelo menos 40 x 40 px.'
    }
    [AiosonRuntimeProbe]::UsePhysicalPixels()
    $chord = Get-ScreenshotChord
    $captureDirectory = Get-CaptureDirectory
    $result.ScreenshotHotkey = $chord.Accelerator
    $result.CaptureDirectory = $captureDirectory
    # Um app recém-iniciado pelo -StartBinary leva alguns segundos para registrar o atalho.
    $hotkeyDeadline = [DateTime]::UtcNow.AddSeconds(15)
    while (-not [AiosonRuntimeProbe]::IsHotkeyOccupied($chord.Flags, $chord.Key) -and
        [DateTime]::UtcNow -lt $hotkeyDeadline) {
        Start-Sleep -Milliseconds 100
    }
    if (-not [AiosonRuntimeProbe]::IsHotkeyOccupied($chord.Flags, $chord.Key)) {
        throw "O atalho de print '$($chord.Accelerator)' não está registrado pelo app."
    }

    # AC-adjustable-selection-01: soltar o mouse marca a região sem gravar nada.
    $pngBefore = Get-CapturePngNames $captureDirectory
    $idsBefore = @(Get-CatalogItems | ForEach-Object id)
    Invoke-MarkedRegion $chord
    if ($null -eq [AiosonRuntimeProbe]::FindWindow($process.Id, $selectionWindowTitle, 100, 20000, 100, 20000)) {
        throw 'Soltar o mouse fechou a seleção em vez de manter a região marcada.'
    }
    $actions = Get-OverlayActions
    foreach ($label in 'Copiar', 'Salvar', 'Cancelar') {
        if (-not $actions.Contains($label)) { throw "A barra da região marcada não mostra '$label'." }
        if (-not $actions[$label]) { throw "A ação '$label' está desabilitada numa região de tamanho válido." }
    }
    Assert-NoNewCapture $pngBefore $idsBefore 'Soltar o mouse'
    $result.ReleaseKeepsRegion = $true

    # AC-adjustable-selection-10: Esc fecha sem PNG nem item novo.
    [AiosonRuntimeProbe]::SendEscape()
    Wait-AiosonWindowHidden $selectionWindowTitle 100 20000 100 20000
    Start-Sleep -Milliseconds 300
    Assert-NoNewCapture $pngBefore $idsBefore 'Esc'
    $result.EscapeLeavesNoFile = $true

    # AC-adjustable-selection-08: Ctrl+C grava, registra e põe imagem e caminho no clipboard.
    Set-Clipboard -Value 'aioson-smoke-reset'
    Invoke-MarkedRegion $chord
    [AiosonRuntimeProbe]::SendCtrl(0x43)
    $copyDeadline = [DateTime]::UtcNow.AddSeconds(8)
    $copiedPath = ''
    do {
        Start-Sleep -Milliseconds 100
        $clipboardValue = ([string](Get-Clipboard -Raw -ErrorAction SilentlyContinue)).Trim()
        if ($clipboardValue.Length -ge 2 -and $clipboardValue.StartsWith('"') -and $clipboardValue.EndsWith('"')) {
            $copiedPath = $clipboardValue.Substring(1, $clipboardValue.Length - 2)
        }
    } while ($copiedPath -eq '' -and [DateTime]::UtcNow -lt $copyDeadline)
    if ($copiedPath -eq '') { throw 'Ctrl+C na região marcada não pôs o caminho entre aspas no clipboard.' }
    $copiedPath = Test-CaptureFile $copiedPath
    if (-not [AiosonRuntimeProbe]::ClipboardHasBitmap()) {
        throw 'Ctrl+C não pôs a imagem no clipboard junto com o caminho.'
    }
    Wait-AiosonWindowHidden $selectionWindowTitle 100 20000 100 20000
    $copiedItem = Wait-NewScreenshotItem $idsBefore 'Copiar'
    if ([string]$copiedItem.frames[0].asset.path -ne $copiedPath) {
        throw 'O item de histórico de Copiar não aponta para o PNG copiado.'
    }
    # AC-adjustable-selection-06: o PNG tem o tamanho físico da região arrastada.
    $draggedSize = "$($RegionRight - $RegionLeft)x$($RegionBottom - $RegionTop)"
    $copiedSize = "$($copiedItem.frames[0].asset.width)x$($copiedItem.frames[0].asset.height)"
    if ($copiedSize -ne $draggedSize) {
        throw "O PNG copiado tem $copiedSize px; a região arrastada tem $draggedSize px."
    }
    $result.CopiedPath = $copiedPath
    $result.CopiedSize = $copiedSize
    $result.CopyVerified = $true

    # AC-adjustable-selection-07: Enter grava a região final, cria o item e abre o editor.
    Start-Sleep -Milliseconds 600
    $idsBeforeSave = @(Get-CatalogItems | ForEach-Object id)
    Invoke-MarkedRegion $chord
    [AiosonRuntimeProbe]::SendKey(0x0D)
    Wait-AiosonWindowHidden $selectionWindowTitle 100 20000 100 20000
    $savedItem = Wait-NewScreenshotItem $idsBeforeSave 'Salvar'
    $result.SavedPath = Test-PngVisualContent ([string]$savedItem.frames[0].asset.path)
    $null = Wait-AiosonWindow 'Aioson Capture' 500 20000 500 20000 8000
    $result.SaveVerified = $true

    # AC-adjustable-selection-07: as capturas de ponteiro transferem o duplo
    # clique ao overlay, mas o clique dentro da região ainda deve salvar.
    $idsBeforeDoubleClick = @(Get-CatalogItems | ForEach-Object id)
    Invoke-MarkedRegion $chord
    $centerX = [int](($RegionLeft + $RegionRight) / 2)
    $centerY = [int](($RegionTop + $RegionBottom) / 2)
    [AiosonRuntimeProbe]::Click($centerX, $centerY)
    Start-Sleep -Milliseconds 110
    [AiosonRuntimeProbe]::Click($centerX, $centerY)
    Wait-AiosonWindowHidden $selectionWindowTitle 100 20000 100 20000
    $doubleClickItem = Wait-NewScreenshotItem $idsBeforeDoubleClick 'Duplo clique'
    $result.DoubleClickPath = Test-PngVisualContent ([string]$doubleClickItem.frames[0].asset.path)
    $result.DoubleClickVerified = $true
}

$output = [pscustomobject]$result
if (-not [string]::IsNullOrWhiteSpace($EvidencePath)) {
    $parent = Split-Path -Parent $EvidencePath
    if (-not [string]::IsNullOrWhiteSpace($parent)) {
        [System.IO.Directory]::CreateDirectory($parent) | Out-Null
    }
    $output | ConvertTo-Json -Depth 8 | Set-Content -LiteralPath $EvidencePath -Encoding utf8
}
$output
