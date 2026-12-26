# install.ps1 — one-line installer for prebuilt meow on Windows (x86_64).
#
#   iwr -useb https://raw.githubusercontent.com/SachinyadavAug20/Meow/main/install.ps1 | iex
#
# Downloads the latest Windows .zip release, extracts meow.exe to
# $env:LOCALAPPDATA\meow\bin, and adds that directory to the user PATH.
# Archive name matches .github/workflows/release.yml:
#   meow-<tag>-x86_64-pc-windows-msvc.zip

$ErrorActionPreference = 'Stop'

$repo  = "SachinyadavAug20/Meow"
$api   = "https://api.github.com/repos/$repo/releases/latest"
$target = "x86_64-pc-windows-msvc"

Write-Host "Fetching latest release for $target from $api ..."
$release = Invoke-RestMethod -Uri $api -Method Get
$tag = $release.tag_name

if ([string]::IsNullOrWhiteSpace($tag)) {
    Write-Error "No release is tagged yet for $repo; nothing to install."
    exit 1
}

$zipName = "meow-${tag}-${target}.zip"
$url     = "https://github.com/$repo/releases/download/$tag/$zipName"

Write-Host "Downloading $url ..."
$zipPath = "$env:TEMP\meow-$tag.zip"
Invoke-WebRequest -Uri $url -OutFile $zipPath

$tmpDir  = Join-Path $env:TEMP ("meow-extract-$tag")
$installDir = Join-Path $env:LOCALAPPDATA "meow\bin"

Remove-Item -Recurse -Force $tmpDir -ErrorAction SilentlyContinue
New-Item -ItemType Directory -Force -Path $tmpDir | Out-Null
New-Item -ItemType Directory -Force -Path $installDir | Out-Null

Expand-Archive -Path $zipPath -DestinationPath $tmpDir -Force

$exeSrc = Join-Path $tmpDir "meow.exe"
if (-not (Test-Path $exeSrc)) {
    # Some zip tools nest a top-level folder; search for meow.exe.
    $exeSrc = Get-ChildItem -Path $tmpDir -Filter meow.exe -Recurse | Select-Object -First 1
    if (-not $exeSrc) { Write-Error "meow.exe not found in $zipName"; exit 1 }
    $exeSrc = $exeSrc.FullName
}

$exeDest = Join-Path $installDir "meow.exe"
Copy-Item -Path $exeSrc -Destination $exeDest -Force

# Add to user PATH (persists across sessions).
$currentPath = [Environment]::GetEnvironmentVariable("Path", "User")
if (-not $currentPath) { $currentPath = "" }
$sep = [System.IO.Path]::PathSeparator
if ($currentPath -notlike "*$installDir*") {
    $newPath = ($currentPath.TrimEnd($sep) + $sep + $installDir)
    [Environment]::SetEnvironmentVariable("Path", $newPath, "User")
    Write-Host "Added $installDir to your user PATH. Restart your shell to pick it up."
} else {
    Write-Host "$installDir is already on your user PATH."
}

Write-Host "Installed meow to $exeDest"
Write-Host "From source fallback: cargo install --path crates/meow-app --locked --force"
