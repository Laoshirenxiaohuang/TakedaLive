import java.util.Properties

plugins {
    id("com.android.application")
    id("org.jetbrains.kotlin.android")
}

val localProps = Properties().apply {
    val f = rootProject.file("local.properties")
    if (f.isFile) f.inputStream().use { load(it) }
}

fun propOrEnv(name: String): String =
    (System.getenv(name) ?: localProps.getProperty(name) ?: "").trim()

val ksPath = propOrEnv("TAKEDA_KEYSTORE_PATH").ifBlank { "../takedalive-release.jks" }
val ksFile = file(ksPath)
val ksPass = propOrEnv("TAKEDA_KEYSTORE_PASS")
val ksAlias = propOrEnv("TAKEDA_KEY_ALIAS")
val ksKeyPass = propOrEnv("TAKEDA_KEY_PASS")
val hasReleaseSigning = ksFile.isFile && ksPass.isNotEmpty() && ksAlias.isNotEmpty() && ksKeyPass.isNotEmpty()

val isPublicRelease = (project.findProperty("TAKEDA_PUBLIC_RELEASE")?.toString()?.equals("true", ignoreCase = true) == true)
val localZhipuKey = if (isPublicRelease) "" else propOrEnv("TAKEDA_LOCAL_ZHIPU_KEY")
val escapedZhipuKey = localZhipuKey.replace("\\", "\\\\").replace("\"", "\\\"")

android {
    namespace = "com.takedalive.app"
    compileSdk = 34

    defaultConfig {
        applicationId = "com.takedalive.app"
        minSdk = 26
        targetSdk = 34
        versionCode = 4
        versionName = "1.2.0"

        resourceConfigurations += listOf("en", "zh")
        buildConfigField("String", "DEFAULT_ZHIPU_API_KEY", "\"$escapedZhipuKey\"")
    }

    signingConfigs {
        if (hasReleaseSigning) {
            create("release") {
                storeFile = ksFile
                storePassword = ksPass
                keyAlias = ksAlias
                keyPassword = ksKeyPass
            }
        }
    }

    buildTypes {
        release {
            isMinifyEnabled = true
            isShrinkResources = true
            if (hasReleaseSigning) {
                signingConfig = signingConfigs.getByName("release")
            }
            proguardFiles(
                getDefaultProguardFile("proguard-android-optimize.txt"),
                "proguard-rules.pro"
            )
        }
        debug {
            applicationIdSuffix = ".debug"
        }
    }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }
    kotlinOptions {
        jvmTarget = "17"
    }

    buildFeatures {
        viewBinding = true
        buildConfig = true
    }

    packaging {
        resources {
            excludes += setOf(
                "/META-INF/{AL2.0,LGPL2.1}",
                "META-INF/DEPENDENCIES"
            )
        }
    }
}

dependencies {
    implementation("androidx.core:core-ktx:1.13.1")
    implementation("androidx.appcompat:appcompat:1.7.0")
    implementation("com.google.android.material:material:1.12.0")
    implementation("androidx.constraintlayout:constraintlayout:2.1.4")
    implementation("androidx.recyclerview:recyclerview:1.3.2")
    implementation("androidx.lifecycle:lifecycle-runtime-ktx:2.8.6")
    implementation("org.jetbrains.kotlinx:kotlinx-coroutines-android:1.8.1")

    implementation("com.squareup.okhttp3:okhttp:4.12.0")

    implementation("androidx.media3:media3-exoplayer:1.4.1")
    implementation("androidx.media3:media3-exoplayer-hls:1.4.1")
    implementation("androidx.media3:media3-ui:1.4.1")
    implementation("androidx.media3:media3-datasource-okhttp:1.4.1")

    testImplementation("junit:junit:4.13.2")
    testImplementation("org.json:json:20240303")
    testImplementation("org.jetbrains.kotlinx:kotlinx-coroutines-test:1.8.1")
}
