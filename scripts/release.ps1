$ErrorActionPreference = "Stop"

$root = Split-Path -Parent $PSScriptRoot
$release = Join-Path $root "release"
$key = if ($env:COFFEE_SIGNING_KEY) { $env:COFFEE_SIGNING_KEY } else { Join-Path $env:USERPROFILE ".coffee\coffee-updater.key" }
$repo = "liuxium-labs/Coffee"

if (-not (Test-Path $key)) {
    throw "Signing key not found at $key"
}

$targets = @(
    @{ Triple = "x86_64-pc-windows-msvc"; Asset = "Coffee-Installer-x86_64.exe"; Platform = "windows-x86_64" },
    @{ Triple = "aarch64-pc-windows-msvc"; Asset = "Coffee-Installer-Arm_Aarch64.exe"; Platform = "windows-aarch64" },
    @{ Triple = "i686-pc-windows-msvc"; Asset = "Coffee-Installer-x86.exe"; Platform = "windows-i686" }
)

Get-Process coffee -ErrorAction SilentlyContinue | Stop-Process -Force

$env:TAURI_SIGNING_PRIVATE_KEY = $key
$env:TAURI_SIGNING_PRIVATE_KEY_PASSWORD = ""

$version = (Get-Content (Join-Path $root "package.json") -Raw | ConvertFrom-Json).version

if (Test-Path $release) {
    Remove-Item $release -Recurse -Force
}
New-Item -ItemType Directory -Path $release | Out-Null

Push-Location $root
try {
    foreach ($target in $targets) {
        Write-Host "Building $($target.Triple)"
        npm run tauri build -- --target $target.Triple
        if ($LASTEXITCODE -ne 0) {
            throw "Build failed for $($target.Triple)"
        }

        $bundle = Join-Path $root "src-tauri\target\$($target.Triple)\release\bundle\nsis"
        $installer = Get-ChildItem $bundle -Filter "*_$version*-setup.exe" | Select-Object -First 1
        if (-not $installer) {
            throw "No installer for version $version in $bundle"
        }

        Copy-Item $installer.FullName (Join-Path $release $target.Asset)
        Copy-Item "$($installer.FullName).sig" (Join-Path $release "$($target.Asset).sig")
    }

    Write-Host "Building the setup bootstrapper"
    Push-Location (Join-Path $root "installer")
    cargo build --release --target i686-pc-windows-msvc
    if ($LASTEXITCODE -ne 0) {
        throw "Bootstrapper build failed"
    }
    Pop-Location
    Copy-Item (Join-Path $root "installer\target\i686-pc-windows-msvc\release\CoffeeSetup.exe") (Join-Path $release "CoffeeSetup.exe")
}
finally {
    Pop-Location
}

$platforms = [ordered]@{}
foreach ($target in $targets) {
    $platforms[$target.Platform] = [ordered]@{
        signature = (Get-Content (Join-Path $release "$($target.Asset).sig") -Raw).Trim()
        url = "https://github.com/$repo/releases/latest/download/$($target.Asset)"
    }
}

$manifest = [ordered]@{
    version = $version
    notes = "See the release notes on GitHub."
    pub_date = (Get-Date).ToUniversalTime().ToString("yyyy-MM-ddTHH:mm:ssZ")
    platforms = $platforms
}

$json = $manifest | ConvertTo-Json -Depth 5
[System.IO.File]::WriteAllText((Join-Path $release "latest.json"), $json, (New-Object System.Text.UTF8Encoding $false))

Write-Host ""
Write-Host "Release $version ready in $release"
Get-ChildItem $release | Format-Table Name, @{ Name = "MB"; Expression = { [math]::Round($_.Length / 1MB, 2) } } -AutoSize
