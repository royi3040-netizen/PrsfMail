# PrsfMail browser/WASM build. Browser does not support desktop IMAP/SMTP Gmail.
Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'
function Assert-Success([string] $Message) { if ($LASTEXITCODE -ne 0) { throw "$Message (exit $LASTEXITCODE)" } }
$Root = (Resolve-Path (Join-Path $PSScriptRoot '../..')).Path
$Work = $env:PRSFCOMPILATION_BUILD_WORK_DIR
$Output = $env:PRSFCOMPILATION_BUILD_OUTPUT
if ([string]::IsNullOrWhiteSpace($Work) -or [string]::IsNullOrWhiteSpace($Output) -or [string]::IsNullOrWhiteSpace($env:CARGO_TARGET_DIR) -or [string]::IsNullOrWhiteSpace($env:CARGO_HOME) -or [string]::IsNullOrWhiteSpace($env:RUSTUP_HOME)) {
    throw 'PrsfMail must be built through PrsfCompilation (managed DATA and Rust variables required).'
}
New-Item -ItemType Directory -Force -Path $Work, (Split-Path -Parent $Output) | Out-Null
$Source = Join-Path $Root 'source/mailcraft'
if (-not (Test-Path -LiteralPath (Join-Path $Source 'Cargo.toml'))) {
    $Source = Join-Path $Work 'mailcraft-source'
    if (-not (Test-Path -LiteralPath (Join-Path $Source 'Cargo.toml'))) {
        if (-not (Get-Command git -ErrorAction SilentlyContinue)) { throw 'Git or full local source/mailcraft directory required.' }
        & git clone --depth 1 https://github.com/UCS-Care-Group/mailcraft.git $Source
        Assert-Success 'Download MailCraft source'
    }
}
# MailCraft needs Rust 1.95 or newer. An older "stable" kept in TOOLS stops the build with
# "requires rustc 1.95": then the local stable is updated (inside TOOLS only; nothing else changes).
function Test-RustReady {
    $Version = (& rustc +stable --version 2>$null)
    if ($LASTEXITCODE -ne 0 -or $Version -notmatch '^rustc (\d+\.\d+)') { return $false }
    return ([version]$Matches[1] -ge [version]'1.95')
}
if (-not (Test-RustReady)) {
    Write-Output 'Updating the local Rust stable toolchain (MailCraft needs Rust 1.95 or newer) ...'
    & rustup toolchain install stable-x86_64-pc-windows-msvc --profile minimal --no-self-update
    Assert-Success 'Rust stable toolchain update'
    if (-not (Test-RustReady)) { throw 'Rust 1.95 or newer is required.' }
}
& rustup target add wasm32-unknown-unknown --toolchain stable
Assert-Success 'Rust WASM target setup'
# Git dependencies (winit) have long paths: use Git itself with long paths, for this build only.
$env:CARGO_NET_GIT_FETCH_WITH_CLI = 'true'
$Count = if ($env:GIT_CONFIG_COUNT) { [int]$env:GIT_CONFIG_COUNT } else { 0 }
[Environment]::SetEnvironmentVariable("GIT_CONFIG_KEY_$Count", 'core.longpaths', 'Process')
[Environment]::SetEnvironmentVariable("GIT_CONFIG_VALUE_$Count", 'true', 'Process')
$env:GIT_CONFIG_COUNT = [string]($Count + 1)
if (-not (Get-Command trunk -ErrorAction SilentlyContinue)) { throw 'Trunk is unavailable. Run tool preparation in PrsfCompilation.' }
$Web = Join-Path $Source 'apps/mailcraft-web'
if (-not (Test-Path -LiteralPath (Join-Path $Web 'index.html'))) { throw "MailCraft web entry point missing: $Web" }
$Dist = Join-Path $Work 'prsfmail-web-dist'
if (Test-Path -LiteralPath $Dist) { Remove-Item -LiteralPath $Dist -Recurse -Force }
Push-Location $Web
try {
    & trunk build --release --dist $Dist
    Assert-Success 'Trunk browser build'
} finally { Pop-Location }
if (-not (Test-Path -LiteralPath (Join-Path $Dist 'index.html'))) { throw 'Web build has no index.html' }
foreach ($Name in @('LICENSE-MIT','LICENSE-APACHE','NOTICE','ATTRIBUTION.md')) {
    $File = Join-Path $Source $Name
    if (Test-Path -LiteralPath $File) { Copy-Item -LiteralPath $File -Destination $Dist }
}
if (Test-Path -LiteralPath $Output) { Remove-Item -LiteralPath $Output -Force }
# ZIP entries with forward slashes (a server unpacks them correctly; Compress-Archive may write '\').
Add-Type -AssemblyName System.IO.Compression
Add-Type -AssemblyName System.IO.Compression.FileSystem
$DistRoot = (Get-Item -LiteralPath $Dist).FullName.TrimEnd('\','/')
$Archive = [IO.Compression.ZipFile]::Open($Output, [IO.Compression.ZipArchiveMode]::Create)
try {
    foreach ($Item in Get-ChildItem -LiteralPath $DistRoot -Recurse -File -Force) {
        if ($Item.Attributes -band [IO.FileAttributes]::ReparsePoint) { throw "Unexpected link in package: $($Item.Name)" }
        $Relative = $Item.FullName.Substring($DistRoot.Length + 1).Replace('\','/')
        [IO.Compression.ZipFileExtensions]::CreateEntryFromFile($Archive, $Item.FullName, $Relative, [IO.Compression.CompressionLevel]::Optimal) | Out-Null
    }
} finally { $Archive.Dispose() }
if (-not (Test-Path -LiteralPath $Output) -or (Get-Item -LiteralPath $Output).Length -lt 1024) { throw 'Missing or empty output ZIP.' }
Write-Output "SUCCESS: $Output"
