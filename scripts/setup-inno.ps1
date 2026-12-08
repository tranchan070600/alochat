# Resolve Inno Setup 6 for CI. Install only into the supplied tools directory.
param([Parameter(Mandatory = $true)][string]$InstallDir)
$ErrorActionPreference = 'Stop'
$existing = 'C:\Program Files (x86)\Inno Setup 6\ISCC.exe'
if (Test-Path -LiteralPath $existing) {
    Write-Output $existing
    exit 0
}
$resolvedDir = [IO.Path]::GetFullPath($InstallDir)
New-Item -ItemType Directory -Force -Path $resolvedDir | Out-Null
$setup = Join-Path $resolvedDir 'innosetup-6.7.4.exe'
Invoke-WebRequest -Uri 'https://github.com/jrsoftware/issrc/releases/download/is-6_7_4/innosetup-6.7.4.exe' -OutFile $setup
if ((Get-AuthenticodeSignature -LiteralPath $setup).Status -ne 'Valid') {
    throw 'Inno Setup signature verification failed'
}
$installation = Start-Process -FilePath $setup -ArgumentList @(
    '/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART', '/CURRENTUSER', '/NOICONS',
    ('/DIR="' + $resolvedDir + '"')
) -WindowStyle Hidden -PassThru -Wait
if ($installation.ExitCode -ne 0) { throw "Inno Setup failed: $($installation.ExitCode)" }
$compiler = Join-Path $resolvedDir 'ISCC.exe'
if (-not (Test-Path -LiteralPath $compiler)) { throw 'Inno Setup compiler is missing after installation' }
Write-Output $compiler
