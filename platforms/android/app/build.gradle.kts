plugins {
    id("com.android.application")
    id("org.jetbrains.kotlin.plugin.compose")
}

android {
    namespace = "dev.saola.example"
    compileSdk = 36
    defaultConfig {
        applicationId = "org.saolabs.example.todo"
        minSdk = 26
        targetSdk = 36
        versionCode = 1
        versionName = "0.1.0"
    }
    buildFeatures { compose = true }
    sourceSets {
        getByName("main") {
            kotlin.srcDirs("src/main/kotlin", "../generated")
        }
    }
}

dependencies {
    implementation(project(":saolanative"))
    implementation(platform("androidx.compose:compose-bom:2025.09.00"))
    implementation("androidx.compose.material3:material3")
    implementation("androidx.activity:activity-compose:1.10.1")
    implementation("androidx.lifecycle:lifecycle-runtime-compose:2.9.2")
    implementation("org.jetbrains.kotlinx:kotlinx-coroutines-android:1.10.2")
}
if (rootProject.file("saola-ui-libraries.app.gradle.kts").exists()) apply(from = rootProject.file("saola-ui-libraries.app.gradle.kts"))
