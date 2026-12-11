param(
    [Parameter(Mandatory)][string]$Baseline,
    [Parameter(Mandatory)][string]$Candidate,
    [Parameter(Mandatory)][ValidatePattern('^[a-fA-F0-9]{64}$')][string]$CandidateBinarySha256,
    [Parameter(Mandatory)][ValidatePattern('^[a-f0-9]{40}$')][string]$CandidateRevision,
    [Parameter(Mandatory)][string]$Driver,
    [Parameter(Mandatory)][string]$WorkRoot,
    [ValidatePattern('^\d+\.\d+\.\d+$')][string]$BaselineVersion,
    [ValidatePattern('^\d+\.\d+\.\d+$')][string]$CandidateVersion,
    [ValidatePattern('^[a-fA-F0-9]{40}$')][string]$PublisherThumbprint,
    [switch]$RequireClient
)

$ErrorActionPreference = 'Stop'
if (!$BaselineVersion) { $BaselineVersion = (Get-Item -LiteralPath $Baseline).VersionInfo.ProductVersion }
if (!$CandidateVersion) { $CandidateVersion = (Get-Item -LiteralPath $Candidate).VersionInfo.ProductVersion }
if ($BaselineVersion -notmatch '^\d+\.\d+\.\d+$' -or $CandidateVersion -notmatch '^\d+\.\d+\.\d+$' -or
    [version]$BaselineVersion -ge [version]$CandidateVersion) {
    throw 'Expected explicit or embedded installer versions in increasing order.'
}
function Assert-PublisherSignature([string]$File) {
    $signature = Get-AuthenticodeSignature -LiteralPath (Resolve-Path -LiteralPath $File).Path
    if ($signature.Status -ne 'Valid' -or !$signature.TimeStamperCertificate -or
        $signature.SignerCertificate.Thumbprint -ne $PublisherThumbprint) {
        throw 'Expected a trusted, timestamped Authenticode signature from the specified publisher.'
    }
}
if ($PublisherThumbprint) {
    Assert-PublisherSignature $Candidate
}
if ($RequireClient) {
    $system = Get-ItemProperty -LiteralPath 'HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion'
    if ($system.InstallationType -cne 'Client' -or [int]$system.CurrentBuild -lt 22000 -or
        [System.Runtime.InteropServices.RuntimeInformation]::OSArchitecture -ne [System.Runtime.InteropServices.Architecture]::X64) {
        throw 'This check requires a Windows 11 x64 client.'
    }
    Write-Output "Testing Windows 11 x64 client build $($system.CurrentBuild).$($system.UBR)."
}
$key = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\MarketWeft'
$shortcut = Join-Path ([Environment]::GetFolderPath('Programs')) 'MarketWeft.lnk'
if ((Test-Path -LiteralPath $key) -or (Test-Path -LiteralPath $shortcut)) {
    throw 'Use a verification account without an existing MarketWeft installation.'
}
$scratch = (New-Item -ItemType Directory -Path (Join-Path (Resolve-Path -LiteralPath $WorkRoot).Path ('marketweft-windows-' + [Guid]::NewGuid().ToString('N')))).FullName
$directory = Join-Path $scratch 'installed terminal'
$workspace = (New-Item -ItemType Directory -Path (Join-Path $scratch 'workspace')).FullName
$binary = Join-Path $directory 'marketweft-desktop.exe'
$sentinel = Join-Path $directory 'user-created.txt'

function Install-Package([string]$Package, [string]$Version) {
    $setup = (Resolve-Path -LiteralPath $Package).Path
    $hash = (Get-FileHash -LiteralPath $setup -Algorithm SHA256).Hash.ToLowerInvariant()
    if ((Get-Content -LiteralPath "$setup.sha256") -cne "$hash  $([IO.Path]::GetFileName($setup))") {
        throw 'The installer does not match its SHA-256 sidecar.'
    }
    $process = Start-Process -FilePath $setup -ArgumentList "/S /D=$directory" -WindowStyle Hidden -Wait -PassThru
    if ($process.ExitCode -ne 0) { throw "Installer exited with $($process.ExitCode)." }
    $record = Get-ItemProperty -LiteralPath $key
    if ($record.DisplayVersion -cne $Version -or $record.InstallLocation -ne $directory -or !(Test-Path -LiteralPath $shortcut -PathType Leaf)) {
        throw 'The installer registration or Start menu shortcut is incorrect.'
    }
}

function Verify-Workspace([string]$Phase) {
    python -B apps/desktop/tests/import_webview.py $binary --driver $Driver --workspace $workspace --phase $Phase
    if ($LASTEXITCODE -ne 0) { throw "WebView2 verification failed in phase $Phase." }
}

try {
    Install-Package $Baseline $BaselineVersion
    Verify-Workspace seed
    Verify-Workspace reopen
    Set-Content -LiteralPath $sentinel -Value 'preserve this user file'
    Install-Package $Candidate $CandidateVersion
    if ((Get-FileHash -LiteralPath $binary).Hash -ne $CandidateBinarySha256) {
        throw 'The installed executable differs from the candidate build.'
    }
    if ((Get-Content -LiteralPath (Join-Path $directory 'source-revision.txt')) -cne $CandidateRevision) {
        throw 'The installed source revision differs from the expected candidate.'
    }
    if ($PublisherThumbprint) {
        Assert-PublisherSignature $binary
    }
    Verify-Workspace reopen
} finally {
    $uninstaller = Join-Path $directory 'Uninstall.exe'
    if (Test-Path -LiteralPath $uninstaller -PathType Leaf) {
        $copy = Join-Path $scratch 'uninstall-verified.exe'
        Copy-Item -LiteralPath $uninstaller -Destination $copy
        $process = Start-Process -FilePath $copy -ArgumentList "/S _?=$directory" -WindowStyle Hidden -Wait -PassThru
        if ($process.ExitCode -ne 0) { throw "Uninstaller exited with $($process.ExitCode)." }
    }
}
if ((Test-Path -LiteralPath $key) -or (Test-Path -LiteralPath $shortcut) -or (Test-Path -LiteralPath $binary) -or
    (Get-Content -LiteralPath $sentinel) -cne 'preserve this user file') {
    throw 'Uninstall did not remove the application registration and executable or preserve the user file.'
}
Write-Output "Verified Windows x64 installation, $BaselineVersion to $CandidateVersion upgrade, saved workspace and uninstall."
