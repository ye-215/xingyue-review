$ErrorActionPreference = "Stop"
Set-Location (Join-Path $PSScriptRoot "..")
if (-not $env:CARGO_BUILD_JOBS) { $env:CARGO_BUILD_JOBS = "2" }
$version = (Select-String -Path Cargo.toml -Pattern '^version\s*=\s*"([^"]+)"').Matches[0].Groups[1].Value
cargo build --release --bin xingyue
if ($LASTEXITCODE -ne 0) { throw "cargo build failed" }
$dist = Join-Path (Resolve-Path "..\..").Path "dist"
New-Item -ItemType Directory -Force -Path $dist | Out-Null
$stage = Join-Path $dist "starread-windows-x64"
if (Test-Path $stage) { Remove-Item $stage -Recurse -Force }
New-Item -ItemType Directory -Force -Path $stage | Out-Null
Copy-Item "target\release\xingyue.exe" (Join-Path $stage "xingyue.exe") -Force
Copy-Item "WINDOWS.md" (Join-Path $stage "使用说明.md") -Force
$zip = Join-Path $dist "星阅Windows-v$version-x64.zip"
Compress-Archive -Path (Join-Path $stage "*") -DestinationPath $zip -Force
Write-Host "Built: $zip"
