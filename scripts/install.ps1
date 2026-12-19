[CmdletBinding()]
param(
    [string]$SourcePath,
    [string]$ExpectedSha256,
    [string]$Version,
    [switch]$NoLaunch
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'
[Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12

$Repository = 'sunfhs/codot'
$InstallDirectory = Join-Path $env:LOCALAPPDATA 'Programs\Codot'
$TargetPath = Join-Path $InstallDirectory 'Codot.exe'
$InstalledUninstaller = Join-Path $InstallDirectory 'uninstall.ps1'
$ShortcutPath = Join-Path $env:APPDATA 'Microsoft\Windows\Start Menu\Programs\Codot.lnk'
$DesktopShortcutPath = Join-Path ([Environment]::GetFolderPath('Desktop')) 'Codot.lnk'
$UninstallKey = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\Codot'
$RunKey = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Run'
$TempDirectory = Join-Path ([IO.Path]::GetTempPath()) ('Codot-install-' + [Guid]::NewGuid().ToString('N'))

$StartupWasEnabled = $false
$ExistingStartup = $null
if (Test-Path -LiteralPath $RunKey) {
    $ExistingStartup = try {
        Get-ItemPropertyValue -Path $RunKey -Name 'Codot' -ErrorAction Stop
    }
    catch {
        $null
    }
    $StartupWasEnabled = -not [string]::IsNullOrWhiteSpace($ExistingStartup)
}

function Get-ReleaseAsset {
    param(
        [Parameter(Mandatory = $true)]$Release,
        [Parameter(Mandatory = $true)][string]$Name
    )

    $asset = $Release.assets | Where-Object { $_.name -eq $Name } | Select-Object -First 1
    if (-not $asset) {
        throw "Release asset '$Name' was not found."
    }
    return $asset.browser_download_url
}

function Invoke-ReleaseDownload {
    param(
        [Parameter(Mandatory = $true)][string]$Url,
        [Parameter(Mandatory = $true)][string]$Destination
    )

    Invoke-WebRequest -UseBasicParsing -Headers @{ 'User-Agent' = 'Codot-Installer' } -Uri $Url -OutFile $Destination
}

New-Item -ItemType Directory -Force -Path $TempDirectory | Out-Null

try {
    $StagedExecutable = Join-Path $TempDirectory 'Codot.exe'
    $StagedUninstaller = Join-Path $TempDirectory 'uninstall.ps1'

    if ($SourcePath) {
        $ResolvedSource = (Resolve-Path -LiteralPath $SourcePath).Path
        Copy-Item -LiteralPath $ResolvedSource -Destination $StagedExecutable -Force

        $LocalUninstaller = Join-Path $PSScriptRoot 'uninstall.ps1'
        if (-not (Test-Path -LiteralPath $LocalUninstaller -PathType Leaf)) {
            throw "Local uninstall helper was not found at $LocalUninstaller"
        }
        Copy-Item -LiteralPath $LocalUninstaller -Destination $StagedUninstaller -Force
    }
    else {
        $ApiUrl = if ($Version) {
            "https://api.github.com/repos/$Repository/releases/tags/v$($Version.TrimStart('v'))"
        }
        else {
            "https://api.github.com/repos/$Repository/releases/latest"
        }

        $Release = Invoke-RestMethod -UseBasicParsing -Headers @{ 'User-Agent' = 'Codot-Installer' } -Uri $ApiUrl
        $ExecutableUrl = Get-ReleaseAsset -Release $Release -Name 'Codot.exe'
        $ChecksumUrl = Get-ReleaseAsset -Release $Release -Name 'Codot.exe.sha256'
        $UninstallerUrl = Get-ReleaseAsset -Release $Release -Name 'uninstall.ps1'
        $ChecksumPath = Join-Path $TempDirectory 'Codot.exe.sha256'

        Invoke-ReleaseDownload -Url $ExecutableUrl -Destination $StagedExecutable
        Invoke-ReleaseDownload -Url $ChecksumUrl -Destination $ChecksumPath
        Invoke-ReleaseDownload -Url $UninstallerUrl -Destination $StagedUninstaller

        $ChecksumText = Get-Content -Raw -LiteralPath $ChecksumPath
        if ($ChecksumText -notmatch '(?i)\b([0-9a-f]{64})\b') {
            throw 'The release checksum file is invalid.'
        }
        $ExpectedSha256 = $Matches[1]
    }

    $ActualSha256 = (Get-FileHash -Algorithm SHA256 -LiteralPath $StagedExecutable).Hash
    if ($ExpectedSha256 -and $ActualSha256 -ne $ExpectedSha256.Trim().ToUpperInvariant()) {
        throw "SHA256 mismatch. Expected $ExpectedSha256 but downloaded $ActualSha256."
    }

    $Product = (Get-Item -LiteralPath $StagedExecutable).VersionInfo
    if ($Product.ProductName -ne 'Codot' -or $Product.CompanyName -ne 'sunfhs' -or $Product.OriginalFilename -ne 'Codot.exe') {
        throw 'Expected a Codot executable.'
    }
    $Shell = New-Object -ComObject WScript.Shell
    foreach ($LinkPath in @($ShortcutPath, $DesktopShortcutPath)) {
        if ((Test-Path -LiteralPath $LinkPath) -and $Shell.CreateShortcut($LinkPath).TargetPath -ne $TargetPath) {
            throw "Unrelated shortcut at $LinkPath"
        }
    }
    if ($ExistingStartup -and $ExistingStartup.Trim('"') -ne $TargetPath) { throw 'Unrelated Codot login item.' }
    if (Test-Path -LiteralPath $UninstallKey) {
        $Old = Get-ItemProperty -LiteralPath $UninstallKey
        if ($Old.Publisher -ne 'sunfhs' -or $Old.DisplayIcon -ne $TargetPath) { throw 'Unrelated uninstall entry.' }
    }
    if (Test-Path -LiteralPath $InstallDirectory) {
        if ((Get-Item -LiteralPath $InstallDirectory).Attributes -band [IO.FileAttributes]::ReparsePoint) {
            throw 'Refusing a linked installation directory.'
        }
        foreach ($File in @($TargetPath, $InstalledUninstaller, "$TargetPath.new", "$TargetPath.old")) {
            if ((Test-Path -LiteralPath $File) -and ((Get-Item -LiteralPath $File).Attributes -band [IO.FileAttributes]::ReparsePoint)) {
                throw "Refusing a linked file at $File"
            }
        }
        if ((Test-Path -LiteralPath "$TargetPath.new") -or (Test-Path -LiteralPath "$TargetPath.old")) { throw 'Conflicting backup file.' }
        if (Test-Path -LiteralPath $TargetPath) {
            $Prior = (Get-Item -LiteralPath $TargetPath).VersionInfo
            if (!(Test-Path -LiteralPath $UninstallKey) -or $Prior.ProductName -ne 'Codot' -or $Prior.CompanyName -ne 'sunfhs' -or $Prior.OriginalFilename -ne 'Codot.exe') {
                throw 'Unrelated executable.'
            }
        }
        if ((Test-Path -LiteralPath $InstalledUninstaller) -and (!(Test-Path -LiteralPath $UninstallKey) -or
            $Old.HelperHash -ne (Get-FileHash -LiteralPath $InstalledUninstaller).Hash)) { throw 'Unrecognized uninstall helper.' }
    }
    New-Item -ItemType Directory -Force -Path $InstallDirectory | Out-Null

    Get-CimInstance Win32_Process -Filter "Name='Codot.exe'" -ErrorAction SilentlyContinue |
        Where-Object { $_.ExecutablePath -eq $TargetPath } |
        ForEach-Object { Stop-Process -Id $_.ProcessId -Force }

    $NewPath = "$TargetPath.new"
    $BackupPath = "$TargetPath.old"
    Copy-Item -LiteralPath $StagedExecutable -Destination $NewPath -Force
    Remove-Item -LiteralPath $BackupPath -Force -ErrorAction SilentlyContinue

    $HadPreviousVersion = Test-Path -LiteralPath $TargetPath -PathType Leaf
    if ($HadPreviousVersion) {
        Move-Item -LiteralPath $TargetPath -Destination $BackupPath -Force
    }

    try {
        Move-Item -LiteralPath $NewPath -Destination $TargetPath -Force
    }
    catch {
        Remove-Item -LiteralPath $NewPath -Force -ErrorAction SilentlyContinue
        if ($HadPreviousVersion -and (Test-Path -LiteralPath $BackupPath -PathType Leaf)) {
            Move-Item -LiteralPath $BackupPath -Destination $TargetPath -Force
        }
        throw
    }

    try {
        Copy-Item -LiteralPath $StagedUninstaller -Destination $InstalledUninstaller -Force

        $InstalledVersion = (Get-Item -LiteralPath $TargetPath).VersionInfo.ProductVersion
        if (-not $InstalledVersion) {
            $InstalledVersion = if ($Version) { $Version.TrimStart('v') } elseif (-not $SourcePath) { $Release.tag_name.TrimStart('v') } else { 'unknown' }
        }

        New-Item -Path $UninstallKey -Force | Out-Null
        $UninstallCommand = "powershell.exe -NoProfile -ExecutionPolicy Bypass -File `"$InstalledUninstaller`""
        Set-ItemProperty -Path $UninstallKey -Name DisplayName -Value 'Codot'
        Set-ItemProperty -Path $UninstallKey -Name HelperHash -Value (Get-FileHash -LiteralPath $InstalledUninstaller).Hash
        Set-ItemProperty -Path $UninstallKey -Name DisplayVersion -Value $InstalledVersion
        Set-ItemProperty -Path $UninstallKey -Name Publisher -Value 'sunfhs'
        Set-ItemProperty -Path $UninstallKey -Name DisplayIcon -Value $TargetPath
        Set-ItemProperty -Path $UninstallKey -Name InstallLocation -Value $InstallDirectory
        Set-ItemProperty -Path $UninstallKey -Name URLInfoAbout -Value "https://github.com/$Repository"
        Set-ItemProperty -Path $UninstallKey -Name UninstallString -Value $UninstallCommand
        Set-ItemProperty -Path $UninstallKey -Name QuietUninstallString -Value "$UninstallCommand -Quiet"
        Set-ItemProperty -Path $UninstallKey -Name NoModify -Type DWord -Value 1
        Set-ItemProperty -Path $UninstallKey -Name NoRepair -Type DWord -Value 1

        Set-ItemProperty -Path $RunKey -Name 'Codot' -Value ('"' + $TargetPath + '"')

        foreach ($LinkPath in @($ShortcutPath, $DesktopShortcutPath)) {
            $ShortcutDirectory = Split-Path -Parent $LinkPath
            New-Item -ItemType Directory -Force -Path $ShortcutDirectory | Out-Null
            $Shortcut = $Shell.CreateShortcut($LinkPath)
            $Shortcut.TargetPath = $TargetPath
            $Shortcut.WorkingDirectory = $InstallDirectory
            $Shortcut.IconLocation = "$TargetPath,0"
            $Shortcut.Description = 'Codot'
            $Shortcut.Save()
        }

        # Ask Explorer to refresh shortcut icons after an in-place EXE upgrade.
        # This avoids a stale cached icon while preserving the standard arrow overlay.
        $IconRefreshTool = Join-Path $env:SystemRoot 'System32\ie4uinit.exe'
        if (Test-Path -LiteralPath $IconRefreshTool -PathType Leaf) {
            Start-Process -FilePath $IconRefreshTool -ArgumentList '-show' -WindowStyle Hidden -Wait
        }
    }
    catch {
        if ($HadPreviousVersion -and (Test-Path -LiteralPath $BackupPath -PathType Leaf)) {
            Remove-Item -LiteralPath $TargetPath -Force -ErrorAction SilentlyContinue
            Move-Item -LiteralPath $BackupPath -Destination $TargetPath -Force
        }
        if ($StartupWasEnabled -and $ExistingStartup) {
            Set-ItemProperty -Path $RunKey -Name 'Codot' -Value $ExistingStartup
        }
        throw
    }

    Remove-Item -LiteralPath $BackupPath -Force -ErrorAction SilentlyContinue

    if (-not $NoLaunch) {
        Start-Process -FilePath $TargetPath -WorkingDirectory $InstallDirectory -WindowStyle Hidden
    }

    Write-Output "Codot $InstalledVersion installed to $InstallDirectory"
    Write-Output "SHA256: $ActualSha256"
}
finally {
    $ExpectedTempParent = [IO.Path]::GetFullPath([IO.Path]::GetTempPath()).TrimEnd('\')
    $ResolvedTemp = [IO.Path]::GetFullPath($TempDirectory).TrimEnd('\')
    if ($ResolvedTemp.StartsWith($ExpectedTempParent + '\', [StringComparison]::OrdinalIgnoreCase)) {
        Remove-Item -LiteralPath $ResolvedTemp -Recurse -Force -ErrorAction SilentlyContinue
    }
}
