# PrsfMail Windows build, managed by PrsfCompilation.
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
        $Git = Get-Command git -ErrorAction SilentlyContinue
        if (-not $Git) { throw 'MailCraft source not found. Install Git or place full upstream source under source/mailcraft.' }
        & git clone --depth 1 https://github.com/UCS-Care-Group/mailcraft.git $Source
        Assert-Success 'Download MailCraft source'
    }
}
if (-not (Test-Path -LiteralPath (Join-Path $Source 'Cargo.lock'))) { throw 'Cargo.lock is missing.' }
$Target = 'x86_64-pc-windows-msvc'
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
& rustup target add $Target --toolchain stable
Assert-Success 'Rust Windows target setup'
Write-Output (& rustc +stable --version)
# The Visual Studio C++ linker (link.exe) is required by the MSVC Rust target.
$VsWhere = Join-Path ([Environment]::GetEnvironmentVariable('ProgramFiles(x86)')) 'Microsoft Visual Studio\Installer\vswhere.exe'
if (-not (Test-Path -LiteralPath $VsWhere)) { throw 'Visual Studio C++ build tools are required (Desktop development with C++ and Windows SDK).' }
$Vs = & $VsWhere -latest -products '*' -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath
if ($LASTEXITCODE -ne 0 -or -not $Vs) { throw 'Visual Studio C++ x64 build tools are required (Desktop development with C++ and Windows SDK).' }
# Git dependencies (winit) have long paths: use Git itself with long paths, for this build only.
$env:CARGO_NET_GIT_FETCH_WITH_CLI = 'true'
$Count = if ($env:GIT_CONFIG_COUNT) { [int]$env:GIT_CONFIG_COUNT } else { 0 }
[Environment]::SetEnvironmentVariable("GIT_CONFIG_KEY_$Count", 'core.longpaths', 'Process')
[Environment]::SetEnvironmentVariable("GIT_CONFIG_VALUE_$Count", 'true', 'Process')
$env:GIT_CONFIG_COUNT = [string]($Count + 1)
Push-Location $Source
try {
    & cargo +stable build --release --locked -p mailcraft --target $Target
    Assert-Success 'MailCraft Windows build'
} finally { Pop-Location }
$Exe = Join-Path $env:CARGO_TARGET_DIR "$Target/release/mailcraft.exe"
if (-not (Test-Path -LiteralPath $Exe)) { throw "Built executable not found: $Exe" }
$Stage = Join-Path $Work 'PrsfMail-Windows'
if (Test-Path -LiteralPath $Stage) { Remove-Item -LiteralPath $Stage -Recurse -Force }
New-Item -ItemType Directory -Path $Stage | Out-Null
Copy-Item -LiteralPath $Exe -Destination (Join-Path $Stage 'PrsfMail.exe')
foreach ($Name in @('LICENSE-MIT','LICENSE-APACHE','NOTICE','ATTRIBUTION.md')) {
    $File = Join-Path $Source $Name
    if (Test-Path -LiteralPath $File) { Copy-Item -LiteralPath $File -Destination $Stage }
}
Set-Content -LiteralPath (Join-Path $Stage 'README.txt') -Value 'PrsfMail for Windows, based on MailCraft (MIT OR Apache-2.0).' -Encoding UTF8
if (Test-Path -LiteralPath $Output) { Remove-Item -LiteralPath $Output -Force }
# ZIP entries with forward slashes, files at the root (PrsfSoftware's strict extractor).
Add-Type -AssemblyName System.IO.Compression
Add-Type -AssemblyName System.IO.Compression.FileSystem
$StageRoot = (Get-Item -LiteralPath $Stage).FullName.TrimEnd('\','/')
$Archive = [IO.Compression.ZipFile]::Open($Output, [IO.Compression.ZipArchiveMode]::Create)
try {
    foreach ($Item in Get-ChildItem -LiteralPath $StageRoot -Recurse -File -Force) {
        if ($Item.Attributes -band [IO.FileAttributes]::ReparsePoint) { throw "Unexpected link in package: $($Item.Name)" }
        $Relative = $Item.FullName.Substring($StageRoot.Length + 1).Replace('\','/')
        [IO.Compression.ZipFileExtensions]::CreateEntryFromFile($Archive, $Item.FullName, $Relative, [IO.Compression.CompressionLevel]::Optimal) | Out-Null
    }
} finally { $Archive.Dispose() }
if (-not (Test-Path -LiteralPath $Output) -or (Get-Item -LiteralPath $Output).Length -lt 1024) { throw 'Missing or empty output ZIP.' }
Write-Output "SUCCESS: $Output"
