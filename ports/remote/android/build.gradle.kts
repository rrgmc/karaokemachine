// The versions are in gradle/libs.versions.toml.
buildscript {
    dependencies {
        // The Android plugin compiles Kotlin with the newest one it finds here, and brings an older one.
        classpath(libs.kotlin.gradle)
    }
}

plugins {
    alias(libs.plugins.android.application) apply false
    alias(libs.plugins.kotlin.compose) apply false
}
