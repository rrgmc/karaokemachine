import javax.xml.parsers.DocumentBuilderFactory
import org.jetbrains.kotlin.gradle.dsl.JvmTarget
import org.w3c.dom.Element

plugins {
    alias(libs.plugins.android.application)
    alias(libs.plugins.kotlin.compose)
}

// `appVersionName` and `appVersionCode`: the repository's version, never one of this project's own.
apply(from = rootDir.resolve("../../../tools/port/android-version.gradle"))
val appVersionName = extra["appVersionName"] as String
val appVersionCode = extra["appVersionCode"] as Int

// `KM_ANDROID_KEYSTORE` names the release key, as for the web-based remote. Without it, the debug key
// signs the release build. A name with no file behind it is an error. See `How the Android
// applications are signed` in docs/decisions/remotes.md.
//
// An empty variable counts as none: the release workflow passes a secret that nobody set as one.
fun variable(name: String): String? = System.getenv(name)?.takeIf { it.isNotEmpty() }
val releaseKeystore = variable("KM_ANDROID_KEYSTORE")
if (releaseKeystore != null && !file(releaseKeystore).exists()) {
    throw GradleException("KM_ANDROID_KEYSTORE names a keystore that is not there: $releaseKeystore")
}

val processors = (findProperty("abis") as String? ?: "arm64-v8a,armeabi-v7a").split(',')

android {
    namespace = "com.rrgmc.karaokemachine.remote"
    compileSdk = 37
    // The two other Android projects pin the same one, and tools/port/ndk.sh reads it from the machine's.
    ndkVersion = "28.2.13676358"

    defaultConfig {
        // **The released app's**, so an update keeps its data. The package above has to be the same: a
        // home screen's icon holds the activity's full name, `com.rrgmc.karaokemachine.remote.MainActivity`.
        applicationId = "com.rrgmc.karaokemachine.remote"
        minSdk = 26
        // From 37 on, Android asks the person before the app may use the home network. See LocalNetwork.
        targetSdk = 37
        versionCode = appVersionCode
        versionName = appVersionName
        testInstrumentationRunner = "androidx.test.runner.AndroidJUnitRunner"
        // Only what cargo built. A library from Maven brings more, and an app that holds one ABI for a
        // part of its libraries installs on that ABI and then fails. `checkNativeLibs` compares the two.
        ndk { abiFilters += processors }
    }

    sourceSets["main"].kotlin.directories += "build/generated/km"

    signingConfigs {
        if (releaseKeystore != null) {
            create("release") {
                storeFile = file(releaseKeystore)
                storePassword = variable("KM_ANDROID_KEYSTORE_PASSWORD")
                keyAlias = variable("KM_ANDROID_KEY_ALIAS") ?: "karaokemachine"
                keyPassword = variable("KM_ANDROID_KEY_PASSWORD") ?: variable("KM_ANDROID_KEYSTORE_PASSWORD")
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

/** The web-based remote's launcher icon: `cargo km-icon` writes it, and a copy would have to follow it. */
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
        fileTree("../../../remote-web/android/app/src/main/res") {
            // Not the plain pictures, which only an Android older than 8 reads.
            include("mipmap-*/ic_launcher.xml", "mipmap-*/ic_launcher_*.png")
        },
    )
}
androidComponents.onVariants { it.sources.res?.addGeneratedSourceDirectory(launcherIcon, LauncherIcon::res) }

/**
 * `libraries.txt`: what Maven puts in a release, each with the licenses that it names. The Licenses page is
 * made from it, by `tools/dev/licenses.py`, which needs no Gradle.
 */
abstract class Libraries : DefaultTask() {
    @get:Input
    abstract val found: ListProperty<String>

    /** Whether the file is only compared. */
    @get:Input
    abstract val check: Property<Boolean>

    @get:Internal
    abstract val list: RegularFileProperty

    @TaskAction
    fun run() {
        val file = list.get().asFile
        val text = found.get().joinToString("") { "$it\n" }
        if (!check.get()) {
            file.writeText(text)
        } else if (!file.exists() || file.readText() != text) {
            throw GradleException(
                "${file.name} is not up to date. Run: tools/port/gradle.sh ports/remote/android libraries, " +
                    "and then: task licenses",
            )
        }
    }
}

/** The names of the licenses in a module's POM, or in the one that it builds on. */
fun licensesOf(module: String): List<String> {
    val pom = configurations.detachedConfiguration(dependencies.create("$module@pom")).singleFile
    fun Element.children(name: String) =
        (0 until childNodes.length).map(childNodes::item).filterIsInstance<Element>().filter { it.tagName == name }
    val root = DocumentBuilderFactory.newInstance().newDocumentBuilder().parse(pom).documentElement
    val names = root.children("licenses").flatMap { it.children("license") }
        .map { it.children("name").single().textContent.trim() }
    if (names.isNotEmpty()) return names
    val parent = root.children("parent").singleOrNull() ?: throw GradleException("$module names no license")
    return licensesOf(
        listOf("groupId", "artifactId", "version").joinToString(":") { parent.children(it).single().textContent.trim() },
    )
}

val releaseLibraries: Provider<List<String>> = provider {
    configurations.getByName("releaseRuntimeClasspath").incoming
        .artifactView { lenient(false) }.artifacts.artifacts
        .mapNotNull { it.id.componentIdentifier as? ModuleComponentIdentifier }
        .distinct()
        .map { "${it.group}:${it.module} | ${licensesOf(it.toString()).joinToString("; ")}" }
        .sorted()
}
tasks.register<Libraries>("libraries") {
    description = "Writes libraries.txt, the list of what Maven puts in a release"
    found = releaseLibraries
    check = false
    list = rootProject.layout.projectDirectory.file("libraries.txt")
}
val checkLibraries = tasks.register<Libraries>("checkLibraries") {
    description = "Fails when libraries.txt is not up to date"
    found = releaseLibraries
    check = true
    list = rootProject.layout.projectDirectory.file("libraries.txt")
}
tasks.matching { it.name == "testDebugUnitTest" || it.name == "preReleaseBuild" }.configureEach { dependsOn(checkLibraries) }

/** Fails where an ABI that the release is for has no Rust core, as after a build with one ABI alone. */
abstract class NativeLibs : DefaultTask() {
    @get:Input
    abstract val abis: ListProperty<String>

    @get:Internal
    abstract val folder: DirectoryProperty

    @TaskAction
    fun check() {
        val missing = abis.get().filterNot { folder.file("$it/libkm_remote_native.so").get().asFile.exists() }
        if (missing.isNotEmpty()) {
            throw GradleException(
                "no Rust core for ${missing.joinToString()}. Run: tools/port/remote/android/core.sh --release",
            )
        }
    }
}
val checkNativeLibs = tasks.register<NativeLibs>("checkNativeLibs") {
    description = "Fails when an ABI of the release has no Rust core"
    abis = processors
    folder = layout.projectDirectory.dir("src/main/jniLibs")
}
tasks.matching { it.name == "preReleaseBuild" }.configureEach { dependsOn(checkNativeLibs) }
