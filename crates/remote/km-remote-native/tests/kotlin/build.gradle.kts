plugins {
    alias(libs.plugins.kotlin.jvm)
}

// Both are written by the script that runs this: the Kotlin that the generator wrote, and the folder
// that holds the library.
val bindings: String by project
val library: String by project

kotlin {
    compilerOptions { allWarningsAsErrors = false }
    sourceSets.main { kotlin.srcDir(bindings) }
}

dependencies {
    implementation(libs.jna)
    implementation(libs.coroutines.core)
    testImplementation(kotlin("test"))
}

tasks.test {
    useJUnitPlatform()
    systemProperty("jna.library.path", library)
    // The machine is another process, and the library is not among the inputs that Gradle watches.
    outputs.upToDateWhen { false }
    testLogging {
        events("passed", "failed")
        exceptionFormat = org.gradle.api.tasks.testing.logging.TestExceptionFormat.FULL
        showStandardStreams = true
    }
}
