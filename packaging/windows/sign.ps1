# Sign a Windows executable or installer with Authenticode.
#
# Usage (PowerShell):
#   $env:WINDOWS_CERT_PFX = "<base64-encoded .pfx>"
#   $env:WINDOWS_CERT_PASSWORD = "<password>"
#   packaging/windows/sign.ps1 -Path src-tauri/target/release/opendive.exe
param(
  [Parameter(Mandatory = $true)]
  [string]$Path
)

$ErrorActionPreference = "Stop"

if (-not $env:WINDOWS_CERT_PFX -or -not $env:WINDOWS_CERT_PASSWORD) {
  Write-Warning "WINDOWS_CERT_PFX / WINDOWS_CERT_PASSWORD not set; skipping signing for $Path"
  exit 0
}

if (-not (Test-Path -LiteralPath $Path)) {
  throw "File not found: $Path"
}

$signtool = Get-Command signtool.exe -ErrorAction SilentlyContinue
if (-not $signtool) {
  throw "signtool.exe not found; install the Windows SDK."
}

$tempDir = if ($env:RUNNER_TEMP) { $env:RUNNER_TEMP } else { [System.IO.Path]::GetTempPath() }
$certPath = Join-Path $tempDir ("opendive-signing-" + [System.Guid]::NewGuid().ToString("N") + ".pfx")
[System.IO.File]::WriteAllBytes($certPath, [Convert]::FromBase64String($env:WINDOWS_CERT_PFX))

try {
  & $signtool.Source sign /fd SHA256 /tr "http://timestamp.digicert.com" /td SHA256 `
    /f $certPath /p $env:WINDOWS_CERT_PASSWORD $Path
  if ($LASTEXITCODE -ne 0) {
    throw "signtool failed with exit code $LASTEXITCODE"
  }
} finally {
  Remove-Item -LiteralPath $certPath -Force -ErrorAction SilentlyContinue
}

Write-Host "Signed $Path"
