pluginManagement { repositories { google(); mavenCentral(); gradlePluginPortal() } }
dependencyResolutionManagement { repositories { google(); mavenCentral() } }
rootProject.name = "saola-example-android"
include(":app", ":saolakit")
project(":saolakit").projectDir = file("../../../saola-native/kotlin/saolakit")
if (file("saola-ui-libraries.settings.gradle.kts").exists()) apply(from = "saola-ui-libraries.settings.gradle.kts")
