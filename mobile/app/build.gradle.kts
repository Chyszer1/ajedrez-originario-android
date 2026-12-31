plugins {
    id("com.android.application")
}

android {
    namespace = "cl.ajedrezoriginario.app"
    compileSdk = 35

    defaultConfig {
        applicationId = "cl.ajedrezoriginario.app"
        minSdk = 26
        targetSdk = 35
        versionCode = 1
        versionName = "0.1.8"

        ndk {
            abiFilters += listOf("arm64-v8a")
        }
    }

    buildTypes {
        release {
            isMinifyEnabled = false
            // Firmado con debug keystore por defecto para instalación directa (sideload)
            // en celular/tablet. Para Google Play, reemplazar por release signingConfig.
            signingConfig = signingConfigs.getByName("debug")
        }
        debug {
            isDebuggable = true
        }
    }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }

    packaging {
        jniLibs {
            useLegacyPackaging = true
        }
    }
}

dependencies {
    implementation(platform("org.jetbrains.kotlin:kotlin-bom:1.8.22"))
    implementation("androidx.appcompat:appcompat:1.7.0")
    implementation("androidx.games:games-activity:3.0.5")
}
