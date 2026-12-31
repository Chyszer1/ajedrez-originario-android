# Compila libchess_app.so (ARM64) y empaqueta el APK instalable de Ajedrez Originario
param(
    [ValidateSet("release", "debug")]
    [string]$Profile = "release"
)

$ErrorActionPreference = "Stop"
$RepoRoot = Split-Path -Parent $MyInvocation.MyCommand.Path
Set-Location $RepoRoot

if (-not $env:ANDROID_HOME) {
    $env:ANDROID_HOME = "$env:LOCALAPPDATA\Android\Sdk"
}
if (-not $env:ANDROID_NDK_HOME) {
    $ndkDir = Get-ChildItem "$env:ANDROID_HOME\ndk" -Directory -ErrorAction SilentlyContinue | Sort-Object Name -Descending | Select-Object -First 1
    if ($ndkDir) { $env:ANDROID_NDK_HOME = $ndkDir.FullName }
}
if (-not $env:JAVA_HOME) {
    $jdkDir = Get-ChildItem "C:\Program Files\Microsoft" -Filter "jdk-17*" -Directory -ErrorAction SilentlyContinue | Select-Object -First 1
    if ($jdkDir) { $env:JAVA_HOME = $jdkDir.FullName }
}

Write-Host "ANDROID_HOME     = $env:ANDROID_HOME"
Write-Host "ANDROID_NDK_HOME = $env:ANDROID_NDK_HOME"
Write-Host "JAVA_HOME        = $env:JAVA_HOME"

$jniDir = Join-Path $RepoRoot "mobile\app\src\main\jniLibs"
$abiDir = Join-Path $jniDir "arm64-v8a"
New-Item -ItemType Directory -Force -Path $abiDir | Out-Null

# 1. Compilar libreria Rust nativa ARM64
$cargoArgs = @("ndk", "-t", "arm64-v8a", "--platform", "26", "-o", $jniDir, "build", "--lib", "-p", "chess_app")
if ($Profile -eq "release") {
    $cargoArgs += "--release"
}
Write-Host "Compilando libchess_app.so ($Profile)..."
& cargo @cargoArgs
if ($LASTEXITCODE -ne 0) { throw "Fallo cargo ndk build" }

# 2. Copiar libc++_shared.so desde el NDK
$cppShared = Join-Path $env:ANDROID_NDK_HOME "toolchains\llvm\prebuilt\windows-x86_64\sysroot\usr\lib\aarch64-linux-android\libc++_shared.so"
if (Test-Path $cppShared) {
    Copy-Item -LiteralPath $cppShared -Destination (Join-Path $abiDir "libc++_shared.so") -Force
}

# 3. Construir APK con Gradle
Set-Location (Join-Path $RepoRoot "mobile")
$gradleTask = if ($Profile -eq "release") { "assembleRelease" } else { "assembleDebug" }
Write-Host "Empaquetando APK ($gradleTask)..."
& .\gradlew.bat $gradleTask
if ($LASTEXITCODE -ne 0) { throw "Fallo Gradle $gradleTask" }

$apkSrc = Join-Path $RepoRoot "mobile\app\build\outputs\apk\$Profile\app-$Profile.apk"
$distDir = Join-Path $RepoRoot "dist"
New-Item -ItemType Directory -Force -Path $distDir | Out-Null
$apkDst = Join-Path $distDir "Ajedrez-Originario-android-arm64.apk"
Copy-Item -LiteralPath $apkSrc -Destination $apkDst -Force

Write-Host ""
Write-Host "APK listo en: $apkDst" -ForegroundColor Green
