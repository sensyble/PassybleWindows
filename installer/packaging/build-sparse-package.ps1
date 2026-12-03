<#
.SYNOPSIS
  Stages the Passyble "package with external location" (sparse package) that gives Pass.exe the
  package identity the Windows 11 passkey plugin API needs, and optionally builds and signs
  Passyble.msix. See Core/desktop-app/README.md ("Windows passkey provider").

.DESCRIPTION
  Writes the package files the app registers when the user turns on "Use Passyble as Windows
  passkey provider":

    <Out>\AppxManifest.xml   name, publisher, version and CLSID filled in
    <Out>\Assets\*.png       the logos the manifest references
    <Out>\Passyble.msix      only with -CertThumbprint / -CreateDevCert / PASSYBLE_PACKAGE_SIGN_THUMBPRINT:
                             the same files packed with MakeAppx and signed

  The installers ship <Out> as <install>\package\. With Developer Mode on, the app registers the
  loose AppxManifest.xml; otherwise it needs the signed Passyble.msix.

  Name, publisher and CLSID come from the variables build.rs compiles into Pass.exe
  (PASSYBLE_PACKAGE_NAME, PASSYBLE_PACKAGE_PUBLISHER, PASSYBLE_PASSKEY_CLSID), with the same
  defaults, so the staged files match the exe built in the same environment.

  The manifest is checked by packing it with MakeAppx (/nv: Pass.exe isn't inside the package)
  when the Windows SDK is installed; -RequireMakeAppx turns a missing SDK into an error.

.PARAMETER Out
  Folder to stage into. Default: Core\desktop-app\src-tauri\package (git-ignored).

.PARAMETER CertThumbprint
  Thumbprint of a code-signing certificate in Cert:\CurrentUser\My: also build and sign
  Passyble.msix. Its subject must equal the publisher. Default: $env:PASSYBLE_PACKAGE_SIGN_THUMBPRINT.

.PARAMETER CreateDevCert
  Create a self-signed code-signing certificate (subject = publisher) in Cert:\CurrentUser\My,
  export its public part to <Out>\..\PassybleDev.cer and sign with it (local testing of the signed
  path; the certificate must then be trusted in Cert:\LocalMachine\TrustedPeople).

.PARAMETER TimestampUrl
  RFC 3161 timestamp server for signtool. Default: http://timestamp.digicert.com.

.EXAMPLE
  powershell -ExecutionPolicy Bypass -File Windows/installer/packaging\build-sparse-package.ps1
#>
[CmdletBinding()]
param(
    [string]$Out,
    [string]$CertThumbprint = $env:PASSYBLE_PACKAGE_SIGN_THUMBPRINT,
    [switch]$CreateDevCert,
    [string]$TimestampUrl = "http://timestamp.digicert.com",
    [switch]$RequireMakeAppx
)

$ErrorActionPreference = "Stop"
# CI always validates the manifest.
if ($env:CI -eq "true") { $RequireMakeAppx = [switch]::new($true) }
$here =Split-Path -Parent $MyInvocation.MyCommand.Path
$repo = Split-Path -Parent (Split-Path -Parent (Split-Path -Parent $here))
$appDir = Join-Path $repo "Core\desktop-app"
if (-not $Out) { $Out = Join-Path $appDir "src-tauri\package" }

# Same variables and defaults as src-tauri/build.rs (a unit test keeps them in sync).
function Get-Setting([string]$name, [string]$default) {
    $value = [Environment]::GetEnvironmentVariable($name)
    if ($value -and $value.Trim()) { return $value.Trim() }
    return $default
}
$name = Get-Setting "PASSYBLE_PACKAGE_NAME" "Sensyble.Passyble"
$publisher = Get-Setting "PASSYBLE_PACKAGE_PUBLISHER" "CN=Sensyble"
$clsid = Get-Setting "PASSYBLE_PASSKEY_CLSID" "2ced63f3-59c6-4471-88dd-ee8d8822ad81"

# 0.1.0 -> 0.1.0.0
$cargo = Get-Content (Join-Path $repo "Core\Cargo.toml") -Raw
if ($cargo -notmatch '(?m)^version\s*=\s*"(\d+)\.(\d+)\.(\d+)') { throw "workspace version not found" }
$version = "$($Matches[1]).$($Matches[2]).$($Matches[3]).0"

function Escape-Xml([string]$s) { [Security.SecurityElement]::Escape($s) }
$template = Join-Path $here "AppxManifest.xml"
$manifest = Get-Content $template -Raw
$defaultClsid = "2ced63f3-59c6-4471-88dd-ee8d8822ad81"
if (-not $manifest.Contains("Id=`"$defaultClsid`"")) { throw "AppxManifest.xml doesn't contain the default CLSID $defaultClsid" }
$manifest = $manifest -replace '(<Identity[^>]*?\sName=")[^"]*(")', "`${1}$(Escape-Xml $name)`${2}"
$manifest = $manifest -replace '(<Identity[^>]*?Publisher=")[^"]*(")', "`${1}$(Escape-Xml $publisher)`${2}"
$manifest = $manifest -replace '(<Identity[^>]*?Version=")[^"]*(")', "`${1}$version`${2}"
$manifest = $manifest.Replace("Id=`"$defaultClsid`"", "Id=`"$clsid`"")
# Drop the template's comment: the staged file is generated.
$manifest = $manifest -replace '(?s)<!--.*?-->\s*', ''

if (Test-Path $Out) { Remove-Item -Recurse -Force $Out }
New-Item -ItemType Directory -Force (Join-Path $Out "Assets") | Out-Null
$Out = (Resolve-Path $Out).Path
[IO.File]::WriteAllText((Join-Path $Out "AppxManifest.xml"), $manifest, (New-Object Text.UTF8Encoding $false))
$icons = Join-Path $appDir "src-tauri\icons"
Copy-Item (Join-Path $icons "icon.png") (Join-Path $Out "Assets\StoreLogo.png")
Copy-Item (Join-Path $icons "icon.png") (Join-Path $Out "Assets\Square150x150Logo.png")
Copy-Item (Join-Path $icons "128x128.png") (Join-Path $Out "Assets\Square44x44Logo.png")
Write-Host "Package files ($name $version, $publisher, CLSID $clsid) -> $Out"

$kits = "${env:ProgramFiles(x86)}\Windows Kits\10\bin"
$sdkBin = Get-ChildItem $kits -Directory -Filter "10.*" -ErrorAction SilentlyContinue |
    Sort-Object { [version]$_.Name } -Descending |
    ForEach-Object { Join-Path $_.FullName "x64" } |
    Where-Object { Test-Path (Join-Path $_ "makeappx.exe") } |
    Select-Object -First 1
$sign = $CertThumbprint -or $CreateDevCert
if (-not $sdkBin) {
    if ($RequireMakeAppx -or $sign) { throw "Windows SDK tools (makeappx.exe) not found under $kits" }
    Write-Warning "Windows SDK not found: the package manifest was not validated with MakeAppx."
    return
}
$makeappx = Join-Path $sdkBin "makeappx.exe"
$signtool = Join-Path $sdkBin "signtool.exe"

# Packed from a copy outside $Out so the .msix never ends up inside itself.
$msix = $null
$stage = Join-Path ([IO.Path]::GetTempPath()) ("passyble-package-" + [guid]::NewGuid().ToString("N"))
New-Item -ItemType Directory -Force $stage | Out-Null
try {
    Copy-Item -Recurse (Join-Path $Out "*") $stage
    $msix = Join-Path ([IO.Path]::GetTempPath()) ("passyble-" + [guid]::NewGuid().ToString("N") + ".msix")
    $packOut = & $makeappx pack /o /nv /d $stage /p $msix 2>&1
    if ($LASTEXITCODE -ne 0) {
        $packOut | ForEach-Object { Write-Host $_ }
        throw "MakeAppx rejected the package manifest"
    }
    Write-Host "MakeAppx: the package manifest is valid"

    if (-not $sign) { return }
    if ($CreateDevCert -and -not $CertThumbprint) {
        $cert = New-SelfSignedCertificate -Type Custom -Subject $publisher -KeyUsage DigitalSignature `
            -FriendlyName "Passyble development package signing" -CertStoreLocation "Cert:\CurrentUser\My" `
            -TextExtension @("2.5.29.37={text}1.3.6.1.5.5.7.3.3", "2.5.29.19={text}")
        $CertThumbprint = $cert.Thumbprint
        $cer = Join-Path (Split-Path -Parent $Out) "PassybleDev.cer"
        Export-Certificate -Cert $cert -FilePath $cer | Out-Null
        Write-Host "Created certificate $CertThumbprint ($publisher), public part: $cer"
        Write-Host "Trust it once (elevated): Import-Certificate -FilePath `"$cer`" -CertStoreLocation Cert:\LocalMachine\TrustedPeople"
    }
    $cert = Get-Item "Cert:\CurrentUser\My\$CertThumbprint" -ErrorAction SilentlyContinue
    if (-not $cert) { $cert = Get-Item "Cert:\LocalMachine\My\$CertThumbprint" -ErrorAction SilentlyContinue }
    if (-not $cert) { throw "Certificate $CertThumbprint not found in Cert:\CurrentUser\My or Cert:\LocalMachine\My" }
    if ($cert.Subject -ne $publisher) {
        throw "The certificate subject ($($cert.Subject)) differs from the package publisher ($publisher): set PASSYBLE_PACKAGE_PUBLISHER to the subject before building Pass.exe."
    }
    $signArgs = @("sign", "/fd", "SHA256", "/sha1", $CertThumbprint)
    # signtool searches the current user's store unless told to use the machine store.
    if ($cert.PSParentPath -like "*LocalMachine*") { $signArgs += "/sm" }
    if ($TimestampUrl -and -not $CreateDevCert) { $signArgs += @("/tr", $TimestampUrl, "/td", "SHA256") }
    & $signtool @signArgs $msix
    if ($LASTEXITCODE -ne 0) { throw "signtool failed" }
    Copy-Item $msix (Join-Path $Out "Passyble.msix")
    Write-Host "Signed package -> $(Join-Path $Out 'Passyble.msix')"
} finally {
    Remove-Item -Recurse -Force $stage -ErrorAction SilentlyContinue
    if ($msix) { Remove-Item -Force $msix -ErrorAction SilentlyContinue }
}
