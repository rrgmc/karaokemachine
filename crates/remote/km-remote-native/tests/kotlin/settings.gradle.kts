// The Kotlin test of the bindings, on a desktop and with no Android in it.
// `tools/port/remote-native/android/test.sh` runs it.

pluginManagement {
    repositories {
        mavenCentral()
        gradlePluginPortal()
    }
}

dependencyResolutionManagement {
    repositories { mavenCentral() }
    versionCatalogs {
        create("libs") {
            from(files("../../../../../ports/remote-native/android/gradle/libs.versions.toml"))
        }
    }
}

rootProject.name = "km-remote-native-test"
