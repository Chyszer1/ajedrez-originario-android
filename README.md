# Ajedrez Originario — Android (Mapuche vs Rapa Nui)

Versión móvil para **Android (celular y tablet)** de [Ajedrez Originario](https://github.com/Chyszer1/ajedrez-originario), construida en **Rust** + **Bevy 0.20** + **Android GameActivity** con soporte táctil y layout adaptable a orientación **vertical (portrait)** y **horizontal (landscape)**.

## Características en Android

- **Controles táctiles nativos:** selección y movimiento de piezas por toque (`Touches`) más botones UI adaptados.
- **Orientación adaptable:** gira libremente entre modo vertical (tablero superior + panel inferior deslizable) y modo horizontal (tablero + panel lateral).
- **100% offline:** reglas completas (`shakmaty`), 9 bots graduados con 29 estrategias catalogadas, análisis táctico jugada por jugada con Motor Rust, sonido WAV y persistencia local SQLite en almacenamiento interno de la app.
- **Estilos intercambiables:** Mapuche vs Rapa Nui y Clásicas Staunton (sprites PNG embebidos en el binario).
- **Compatibilidad:** Android 8.0+ (API 26+) en arquitectura `arm64-v8a`.

## Requisitos para compilar el APK localmente (Windows)

- Rust con target `aarch64-linux-android` (`rustup target add aarch64-linux-android`)
- `cargo-ndk` (`cargo install cargo-ndk --locked`)
- JDK 17 (`JAVA_HOME`)
- Android SDK 35 + Build-Tools + NDK 27 (`ANDROID_HOME`, `ANDROID_NDK_HOME`)

## Compilar el APK

```powershell
powershell -ExecutionPolicy Bypass -File .\build_android_apk.ps1
```

El APK firmado listo para instalar se genera en:

```text
dist\Ajedrez-Originario-android-arm64.apk
```

## Instalar por USB (`adb`)

```powershell
& "$env:LOCALAPPDATA\Android\Sdk\platform-tools\adb.exe" install -r ".\dist\Ajedrez-Originario-android-arm64.apk"
```

## Verificación en escritorio (tests y lint)

```powershell
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```
