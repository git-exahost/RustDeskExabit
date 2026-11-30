# [EXABIT-START] Build script for Exabit Windows variants (full and client-only)
param(
    [ValidateSet("full", "client", "all")]
    [string]$Variant = "all"
)

$ErrorActionPreference = "Stop"

$RepoRoot = (Resolve-Path (Join-Path $PSScriptRoot "..")).Path
$WorkspaceRoot = Split-Path $RepoRoot -Parent

$Version = (Get-Content (Join-Path $RepoRoot "Cargo.toml") | Where-Object { $_ -match '^version\s*=' } | Select-Object -First 1) -replace 'version\s*=\s*"([^"]+)"', '$1'
$Version = $Version.Trim()

$PyDir = "$env:LocalAppData\Programs\Python\Python312"
if (Test-Path $PyDir) {
    $env:PATH = "$PyDir;$PyDir\Scripts;$env:PATH"
}
$env:PATH = "C:\LLVM\bin;C:\flutter\bin;$env:PATH"
$env:LIBCLANG_PATH = "C:\LLVM\bin"
$env:VCPKG_ROOT = "C:\vcpkg"
$env:VCPKG_DEFAULT_HOST_TRIPLET = "x64-windows-static"

function Invoke-ExabitBuild {
    param(
        [string]$ExtraFeatures,
        [string]$OutputExeName
    )

    $DriveLetter = "R:"
    if (Test-Path $DriveLetter) {
        throw "Drive $DriveLetter already exists. Please free it before running build_exabit.ps1."
    }

    subst $DriveLetter "$WorkspaceRoot"
    try {
        $MappedRepo = "$DriveLetter\rustdesk"
        Push-Location $MappedRepo
        try {
            $Features = "hwcodec,vram,flutter"
            if ($ExtraFeatures) {
                $Features = "$Features,$ExtraFeatures"
            }

            Write-Host "=== Building virtual_display dylib ==="
            Push-Location "libs\virtual_display\dylib"
            cargo build --locked --release
            if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
            Pop-Location

            Write-Host "=== Building librustdesk ($Features) ==="
            cargo build --locked --features $Features --lib --release
            if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

            Write-Host "=== Building Flutter Windows release ==="
            Push-Location "flutter"
            flutter build windows --release
            if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
            Pop-Location

            $ReleaseDir = "flutter\build\windows\x64\runner\Release"
            Copy-Item "target\release\deps\dylib_virtual_display.dll" $ReleaseDir -Force

            $RunnerRes = Get-ChildItem "flutter\build\windows\x64" -Recurse -Filter "Runner.res" | Select-Object -First 1
            if ($RunnerRes) {
                Copy-Item $RunnerRes.FullName "libs\portable\Runner.res" -Force
            }

            Write-Host "=== Packing $OutputExeName ==="
            Push-Location "libs\portable"
            python .\generate.py -f "..\..\$ReleaseDir" -o . -e "..\..\$ReleaseDir\rustdesk.exe"
            if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
            Pop-Location

            Move-Item -Force "target\release\rustdesk-portable-packer.exe" $OutputExeName
            Get-Item $OutputExeName | Select-Object FullName, Length, LastWriteTime
        } finally {
            Pop-Location
        }
    } finally {
        subst $DriveLetter /D | Out-Null
    }
}

if ($Variant -eq "full" -or $Variant -eq "all") {
    Invoke-ExabitBuild -ExtraFeatures "" -OutputExeName "RustDesk-Exabit-$Version-install.exe"
}

if ($Variant -eq "client" -or $Variant -eq "all") {
    Invoke-ExabitBuild -ExtraFeatures "exabit-client-only" -OutputExeName "RustDesk-Clientes-Exabit-$Version-install.exe"
}
# [EXABIT-END]
