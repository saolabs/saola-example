pluginManagement { repositories { google(); mavenCentral(); gradlePluginPortal() } }
dependencyResolutionManagement { repositories { google(); mavenCentral() } }
rootProject.name = "saola-example-android"
include(":app", ":saolanative")
project(":saolanative").projectDir = file("../../../saola-native/kotlin/saolanative")
if (file("saola-ui-libraries.settings.gradle.kts").exists()) apply(from = "saola-ui-libraries.settings.gradle.kts")
