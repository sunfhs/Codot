[CmdletBinding()]
param(
    [switch]$RemoveSettings,
    [switch]$Quiet
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

$Root = Join-Path $env:LOCALAPPDATA 'Programs\Codot'
$Target = Join-Path $Root 'Codot.exe'
$Helper = Join-Path $Root 'uninstall.ps1'
$Entry = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\Codot'
$Run = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Run'
$Settings = Join-Path $env:APPDATA 'Codot'

function Assert-NotLinked([string]$Path) {
    if ((Get-Item -LiteralPath $Path -Force).Attributes -band [IO.FileAttributes]::ReparsePoint) {
        throw "Codot refused a linked path: $Path"
    }
}

# Validate everything before stopping even one process. Never infer ownership from a name alone.
foreach ($Path in @((Split-Path $Root -Parent), $Root, $Target, $Helper)) { Assert-NotLinked $Path }
$Record = Get-ItemProperty -LiteralPath $Entry
$Product = (Get-Item -LiteralPath $Target).VersionInfo
if ($Record.DisplayName -ne 'Codot' -or $Record.Publisher -ne 'sunfhs' -or
    $Record.InstallLocation -ne $Root -or $Record.DisplayIcon -ne $Target -or
    $Record.HelperHash -ne (Get-FileHash -LiteralPath $Helper -Algorithm SHA256).Hash -or
    $Product.ProductName -ne 'Codot' -or $Product.CompanyName -ne 'sunfhs' -or
    $Product.OriginalFilename -ne 'Codot.exe') {
    throw 'Codot could not verify this installation. Nothing was removed.'
}
$Links = @(
    (Join-Path $env:APPDATA 'Microsoft\Windows\Start Menu\Programs\Codot.lnk'),
    (Join-Path ([Environment]::GetFolderPath('Desktop')) 'Codot.lnk')
)
$Shell = New-Object -ComObject WScript.Shell
foreach ($Link in $Links) {
    if (Test-Path -LiteralPath $Link -PathType Leaf) {
        Assert-NotLinked $Link
        $Shortcut = $Shell.CreateShortcut($Link)
        if ($Shortcut.TargetPath -eq $Target -and $Shortcut.Description -eq 'Codot' -and !$Shortcut.Arguments) {
            Remove-Item -LiteralPath $Link
        }
    }
}
$Startup = Get-ItemPropertyValue -LiteralPath $Run -Name 'Codot' -ErrorAction SilentlyContinue
if ($Startup -eq ('"' + $Target + '"')) {
    Remove-ItemProperty -LiteralPath $Run -Name 'Codot'
}

Get-CimInstance Win32_Process -Filter "Name='Codot.exe'" |
    Where-Object { $_.ExecutablePath -eq $Target } |
    ForEach-Object { Stop-Process -Id $_.ProcessId -Force }

if ($RemoveSettings -and (Test-Path -LiteralPath $Settings -PathType Container)) {
    Assert-NotLinked $Settings
    foreach ($Name in @('settings-v2.json', 'claude-renewal.json')) {
        $File = Join-Path $Settings $Name
        if (Test-Path -LiteralPath $File -PathType Leaf) {
            Assert-NotLinked $File
            $Data = Get-Content -Raw -LiteralPath $File | ConvertFrom-Json
            $Fields = $Data.PSObject.Properties.Name
            if (($Name -eq 'settings-v2.json' -and $Fields -contains 'panel' -and $Fields -contains 'poll_interval_ms') -or
                ($Name -eq 'claude-renewal.json' -and $Fields -contains 'attempt_unix' -and $Fields -contains 'expiry_advanced')) {
                Remove-Item -LiteralPath $File
            }
        }
    }
}
Remove-Item -LiteralPath $Target
Remove-Item -LiteralPath $Helper
if (!(Get-ChildItem -LiteralPath $Root -Force)) { [IO.Directory]::Delete($Root, $false) }
if (!(Get-ChildItem -LiteralPath $Entry)) { Remove-Item -LiteralPath $Entry }
if (!$Quiet) { Write-Output 'Codot was uninstalled.' }
