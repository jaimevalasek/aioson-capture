<#
.SYNOPSIS
Janela de teste protegida para o smoke de área protegida (AC-adjustable-selection-17).

.DESCRIPTION
Abre uma janela WinForms colorida e aplica SetWindowDisplayAffinity:
  - Monitor: WDA_MONITOR — a janela sai preta em qualquer captura.
  - Exclude: WDA_EXCLUDEFROMCAPTURE — a janela some da captura e aparece o que está atrás.
Com o AIOSON Capture aberto, marque uma região sobre ela: a barra deve avisar antes de
Copiar ou Salvar, com as ações habilitadas. Fora dela, nenhum aviso.

.EXAMPLE
pwsh -File scripts/protected-window-surface.ps1 -Mode Monitor -X 2100 -Y 200
#>
[CmdletBinding()]
param(
    [ValidateSet('Monitor', 'Exclude')]
    [string]$Mode = 'Monitor',
    [int]$X = 160,
    [int]$Y = 120
)

$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Windows.Forms
Add-Type -AssemblyName System.Drawing
Add-Type -Namespace AiosonSmoke -Name DisplayAffinity -MemberDefinition @'
[DllImport("user32.dll", SetLastError = true)]
public static extern bool SetWindowDisplayAffinity(System.IntPtr hWnd, uint dwAffinity);
'@

$affinity = if ($Mode -eq 'Monitor') { 0x1 } else { 0x11 }

$form = New-Object System.Windows.Forms.Form
$form.Text = "AIOSON Capture Protected Surface ($Mode)"
$form.StartPosition = 'Manual'
$form.Location = New-Object System.Drawing.Point($X, $Y)
$form.ClientSize = New-Object System.Drawing.Size(640, 400)
$form.BackColor = [System.Drawing.Color]::FromArgb(234, 88, 12)
$form.TopMost = $true

$label = New-Object System.Windows.Forms.Label
$label.Text = "JANELA PROTEGIDA - $Mode"
$label.Font = New-Object System.Drawing.Font('Segoe UI', 22, [System.Drawing.FontStyle]::Bold)
$label.ForeColor = [System.Drawing.Color]::White
$label.AutoSize = $true
$label.Location = New-Object System.Drawing.Point(40, 40)
$form.Controls.Add($label)

$form.Add_Shown({
    if (-not [AiosonSmoke.DisplayAffinity]::SetWindowDisplayAffinity($form.Handle, [uint32]$affinity)) {
        $code = [System.Runtime.InteropServices.Marshal]::GetLastWin32Error()
        [System.Windows.Forms.MessageBox]::Show("SetWindowDisplayAffinity falhou (erro $code).") | Out-Null
        $form.Close()
    }
})

[void]$form.ShowDialog()
