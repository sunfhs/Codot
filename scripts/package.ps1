[CmdletBinding()]
param(
    [string]$BinaryPath = 'target\release\Codot.exe'
)

$ErrorActionPreference = 'Stop'
$ProjectRoot = Split-Path -Parent $PSScriptRoot
$CargoText = Get-Content -LiteralPath (Join-Path $ProjectRoot 'Cargo.toml') -Raw
$PackageVersion = [regex]::Match($CargoText, '(?m)^version\s*=\s*"([^"]+)"').Groups[1].Value
if (-not $PackageVersion) { throw 'Package version is missing.' }
if (-not [IO.Path]::IsPathRooted($BinaryPath)) {
    $BinaryPath = Join-Path $ProjectRoot $BinaryPath
}
if (-not (Test-Path -LiteralPath $BinaryPath -PathType Leaf)) {
    throw "Build the program first: $BinaryPath"
}

$DistDirectory = Join-Path $ProjectRoot 'dist'
$BundleName = "Codot-v$PackageVersion-windows-x64"
$Stage = Join-Path $DistDirectory ([Guid]::NewGuid().ToString('N'))
$BundleDirectory = Join-Path $Stage $BundleName
New-Item -ItemType Directory -Path $BundleDirectory -Force | Out-Null
Copy-Item -LiteralPath $BinaryPath -Destination (Join-Path $DistDirectory 'Codot.exe') -Force
$Digest = (Get-FileHash -LiteralPath (Join-Path $DistDirectory 'Codot.exe') -Algorithm SHA256).Hash.ToLowerInvariant()
"$Digest  Codot.exe" | Set-Content -LiteralPath (Join-Path $DistDirectory 'Codot.exe.sha256') -Encoding ascii
foreach ($Helper in @('install.ps1', 'uninstall.ps1', 'install.cmd')) {
    Copy-Item -LiteralPath (Join-Path $PSScriptRoot $Helper) -Destination $DistDirectory -Force
}
# Bind the local installer to this build even when the PE lacks ProductVersion.
if ($PackageVersion -notmatch '^[0-9]+\.[0-9]+\.[0-9]+(?:-[A-Za-z0-9.-]+)?$') { throw 'Invalid package version.' }
$Launcher = Join-Path $DistDirectory 'install.cmd'
$Command = Get-Content -LiteralPath $Launcher -Raw
$Command = $Command.Replace('"%APP_SHA256%"', ('"%APP_SHA256%" -Version "' + $PackageVersion + '"'))
[IO.File]::WriteAllText($Launcher, $Command, [Text.Encoding]::ASCII)
foreach ($Asset in @('Codot.exe', 'Codot.exe.sha256', 'install.ps1', 'uninstall.ps1', 'install.cmd')) {
    Copy-Item -LiteralPath (Join-Path $DistDirectory $Asset) -Destination $BundleDirectory -Force
}
Copy-Item -LiteralPath (Join-Path $ProjectRoot 'LICENSE') -Destination $BundleDirectory -Force
Copy-Item -LiteralPath (Join-Path $ProjectRoot 'docs/windows-install.md') -Destination (Join-Path $BundleDirectory 'README.md') -Force
Copy-Item -LiteralPath (Join-Path $ProjectRoot 'docs/windows-beta.zh-CN.md') -Destination $BundleDirectory -Force
Copy-Item -LiteralPath (Join-Path $ProjectRoot 'src/icons/providers/LICENSE') -Destination (Join-Path $BundleDirectory 'PROVIDER-LICENSE') -Force
$Attribution = (Get-Content -Raw -LiteralPath (Join-Path $ProjectRoot 'NOTICE.md')) -split '## macOS component'
$Attribution[0] | Set-Content -LiteralPath (Join-Path $BundleDirectory 'NOTICE.md') -Encoding UTF8
$ZipPath = Join-Path $DistDirectory "$BundleName.zip"
Compress-Archive -Path (Join-Path $BundleDirectory '*') -DestinationPath $ZipPath -Force
Remove-Item -LiteralPath $Stage -Recurse
$ZipDigest = (Get-FileHash -LiteralPath $ZipPath -Algorithm SHA256).Hash.ToLowerInvariant()
"$ZipDigest  $BundleName.zip" | Set-Content -LiteralPath "$ZipPath.sha256" -Encoding ascii
Get-ChildItem -LiteralPath $DistDirectory -File | Select-Object Name, Length
