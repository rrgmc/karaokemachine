import org.jetbrains.kotlin.gradle.dsl.JvmTarget

plugins {
    alias(libs.plugins.android.application)
    alias(libs.plugins.kotlin.compose)
}

// `appVersionName` and `appVersionCode`: the repository's version, never one of this project's own.
apply(from = rootDir.resolve("../../../tools/port/android-version.gradle"))
val appVersionName = extra["appVersionName"] as String
val appVersionCode = extra["appVersionCode"] as Int

// `KM_ANDROID_KEYSTORE` names the release key, as for the current remote. Without it, the debug key
// signs the release build. A name with no file behind it is an error. See `How the Android
// applications are signed` in docs/decisions/remotes.md.
val releaseKeystore = System.getenv("KM_ANDROID_KEYSTORE")?.takeIf { it.isNotEmpty() }
if (releaseKeystore != null && !file(releaseKeystore).exists()) {
    throw GradleException("KM_ANDROID_KEYSTORE names a keystore that is not there: $releaseKeystore")
}

android {
    namespace = "com.rrgmc.karaokemachine.remotenative"
    compileSdk = 37
    // The two other Android projects pin the same one, and tools/port/ndk.sh reads it from the machine's.
    ndkVersion = "28.2.13676358"

    defaultConfig {
        // Its own, so that it installs beside the current remote.
        applicationId = "com.rrgmc.karaokemachine.remotenative"
        minSdk = 26
        // From 37 on, Android asks the person before the app may use the home network. See LocalNetwork.
        targetSdk = 37
        versionCode = appVersionCode
        versionName = appVersionName
        testInstrumentationRunner = "androidx.test.runner.AndroidJUnitRunner"
        // Only what cargo built. A library from Maven brings more, and an app that holds one ABI for a
        // part of its libraries installs on that ABI and then fails.
        ndk {
            abiFilters += (findProperty("abis") as String? ?: "arm64-v8a,armeabi-v7a").split(',')
        }
    }

    sourceSets["main"].kotlin.directories += "build/generated/km"

    signingConfigs {
        if (releaseKeystore != null) {
            create("release") {
                storeFile = file(releaseKeystore)
                storePassword = System.getenv("KM_ANDROID_KEYSTORE_PASSWORD")
                keyAlias = System.getenv("KM_ANDROID_KEY_ALIAS") ?: "karaokemachine"
                keyPassword =
                    System.getenv("KM_ANDROID_KEY_PASSWORD") ?: System.getenv("KM_ANDROID_KEYSTORE_PASSWORD")
                enableV2Signing = true
                enableV3Signing = true
            }
        }
    }

    buildTypes {
        // `-Pshrink` gives a debug build R8 with the release's rules. A class that R8 takes away fails on
        // a device alone, and CoreActivity shows whether the bindings still work.
        debug {
            isMinifyEnabled = hasProperty("shrink")
            proguardFiles(getDefaultProguardFile("proguard-android-optimize.txt"), "proguard-rules.pro")
        }
        release {
            isMinifyEnabled = true
            isShrinkResources = true
            proguardFiles(getDefaultProguardFile("proguard-android-optimize.txt"), "proguard-rules.pro")
            signingConfig = signingConfigs.getByName(if (releaseKeystore != null) "release" else "debug")
        }
    }

    buildFeatures { compose = true }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }

    lint {
        warningsAsErrors = true
        disable += setOf(
            // The versions are pinned on purpose.
            "OldTargetApi", "GradleDependency", "AndroidGradlePluginVersion", "NewerVersionAvailable",
            // A one-color icon is for the wallpaper's colors, which stay off.
            "MonochromeLauncherIcon",
            // A phone and a tablet, whose processors are ARM.
            "ChromeOsAbiSupport",
        )
    }
}

kotlin {
    compilerOptions {
        jvmTarget = JvmTarget.JVM_17
        allWarningsAsErrors = true
    }
}

dependencies {
    implementation(platform(libs.compose.bom))
    implementation(libs.activity.compose)
    implementation(libs.compose.material3)
    implementation(libs.coroutines.android)
    // For the bindings. The `aar` holds the library for each ABI.
    implementation(variantOf(libs.jna) { artifactType("aar") })
    // For the code of a favorites folder.
    implementation(libs.camera.camera2)
    implementation(libs.camera.compose)
    implementation(libs.camera.lifecycle)
    implementation(libs.zxing)

    // The gallery and the previews.
    debugImplementation(libs.compose.tooling)
    debugImplementation(libs.compose.tooling.preview)
    debugImplementation(libs.compose.test.manifest)

    testImplementation(libs.junit)

    androidTestImplementation(platform(libs.compose.bom))
    androidTestImplementation(libs.androidx.espresso)
    androidTestImplementation(libs.androidx.junit)
    androidTestImplementation(libs.androidx.runner)
    androidTestImplementation(libs.compose.test.accessibility)
    androidTestImplementation(libs.compose.test.junit4)
}

/** The current remote's launcher icon: `cargo km-icon` writes it, and a copy would have to follow it. */
abstract class LauncherIcon : DefaultTask() {
    @get:InputFiles
    @get:PathSensitive(PathSensitivity.RELATIVE)
    abstract val icon: ConfigurableFileCollection

    @get:OutputDirectory
    abstract val res: DirectoryProperty

    @TaskAction
    fun copy() {
        val res = res.get().asFile
        res.deleteRecursively()
        icon.files.forEach { it.copyTo(res.resolve(it.parentFile.name).resolve(it.name)) }
    }
}

val launcherIcon = tasks.register<LauncherIcon>("launcherIcon") {
    icon.from(
        fileTree("../../../remote/android/app/src/main/res") {
            // Not the plain pictures, which only an Android older than 8 reads.
            include("mipmap-*/ic_launcher.xml", "mipmap-*/ic_launcher_*.png")
        },
    )
}
androidComponents.onVariants { it.sources.res?.addGeneratedSourceDirectory(launcherIcon, LauncherIcon::res) }
