pluginManagement { repositories { google(); mavenCentral(); gradlePluginPortal() } }
dependencyResolutionManagement { repositories { google(); mavenCentral() } }
rootProject.name = "saola-example-android"
include(":app", ":saolakit")
project(":saolakit").projectDir = file("../../../saola-native/kotlin/saolakit")
