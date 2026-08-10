[CmdletBinding()]
param()

$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Windows.Forms
Add-Type -AssemblyName System.Drawing

$form = New-Object System.Windows.Forms.Form
$form.Text = 'AIOSON Capture Visual Surface'
$form.StartPosition = 'Manual'
$form.Location = New-Object System.Drawing.Point(160, 120)
$form.ClientSize = New-Object System.Drawing.Size(900, 600)
$form.BackColor = [System.Drawing.Color]::FromArgb(244, 247, 250)
$form.TopMost = $true

$title = New-Object System.Windows.Forms.Label
$title.Text = 'CAPTURE REAL - SEM TERMINAL'
$title.Font = New-Object System.Drawing.Font('Segoe UI', 22, [System.Drawing.FontStyle]::Bold)
$title.ForeColor = [System.Drawing.Color]::FromArgb(18, 32, 48)
$title.AutoSize = $true
$title.Location = New-Object System.Drawing.Point(70, 55)
$form.Controls.Add($title)

$subtitle = New-Object System.Windows.Forms.Label
$subtitle.Text = 'Se estas cores aparecerem no PNG, o frame DXGI está correto.'
$subtitle.Font = New-Object System.Drawing.Font('Segoe UI', 12)
$subtitle.ForeColor = [System.Drawing.Color]::FromArgb(55, 70, 85)
$subtitle.AutoSize = $true
$subtitle.Location = New-Object System.Drawing.Point(74, 110)
$form.Controls.Add($subtitle)

$colors = @(
    [System.Drawing.Color]::FromArgb(15, 118, 110),
    [System.Drawing.Color]::FromArgb(37, 99, 235),
    [System.Drawing.Color]::FromArgb(234, 88, 12),
    [System.Drawing.Color]::FromArgb(124, 58, 237)
)
for ($index = 0; $index -lt $colors.Count; $index++) {
    $panel = New-Object System.Windows.Forms.Panel
    $panel.BackColor = $colors[$index]
    $panel.Location = New-Object System.Drawing.Point((75 + ($index * 175)), 190)
    $panel.Size = New-Object System.Drawing.Size(140, 140)
    $form.Controls.Add($panel)
}

$footer = New-Object System.Windows.Forms.Label
$footer.Text = 'AIOSON / VISUAL SMOKE / 2026'
$footer.Font = New-Object System.Drawing.Font('Consolas', 14, [System.Drawing.FontStyle]::Bold)
$footer.ForeColor = [System.Drawing.Color]::FromArgb(18, 32, 48)
$footer.AutoSize = $true
$footer.Location = New-Object System.Drawing.Point(74, 390)
$form.Controls.Add($footer)

[void]$form.ShowDialog()
