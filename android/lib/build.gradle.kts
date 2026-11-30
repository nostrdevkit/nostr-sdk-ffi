import org.gradle.api.publish.maven.MavenPublication
import org.gradle.jvm.tasks.Jar
import org.jetbrains.dokka.Platform
import org.jetbrains.dokka.gradle.DokkaTask

plugins {
    id("com.android.library")
    id("org.jetbrains.kotlin.android") version "2.0.21"
    id("org.jetbrains.dokka")
    id("com.vanniktech.maven.publish") version "0.34.0"
}

repositories {
    mavenCentral()
    google()
}

android {
    namespace = "org.nostrdevkit.sdk"

    compileSdk = 35

    defaultConfig {
        minSdk = 21

        consumerProguardFiles("consumer-rules.pro")
    }

    buildTypes {
        release {
            isMinifyEnabled = false
            proguardFiles(file("proguard-android-optimize.txt"), file("proguard-rules.pro"))
        }
    }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_1_8
        targetCompatibility = JavaVersion.VERSION_1_8
    }

    kotlinOptions {
        jvmTarget = "1.8"
    }

    sourceSets["test"].java.srcDir("../examples")
}

dependencies {
    implementation("net.java.dev.jna:jna:5.17.0@aar")
    implementation("org.jetbrains.kotlinx:kotlinx-coroutines-core:1.10.1")
    implementation("androidx.appcompat:appcompat:1.7.1")
}

tasks.withType<DokkaTask>().configureEach {
    dokkaSourceSets.register("androidMain") {
        platform.set(Platform.jvm)
        classpath.from(android.bootClasspath)
        suppress.set(false)
        sourceRoots.from(file("src/main/kotlin"))
    }
}

val version: String = "0.45.2"
val isSnapshot: Boolean = version.contains("SNAPSHOT")
val dokkaHtml by tasks.existing(DokkaTask::class)
val dokkaJavadocJar by tasks.registering(Jar::class) {
    archiveClassifier.set("javadoc")
    dependsOn(dokkaHtml)
    from(dokkaHtml.flatMap { it.outputDirectory })
}

mavenPublishing {
    configure(com.vanniktech.maven.publish.AndroidSingleVariantLibrary(
        variant = "release",
        sourcesJar = true,
        publishJavadocJar = false,
    ))

    publishToMavenCentral(automaticRelease = !isSnapshot)

    signAllPublications()

    coordinates("org.nostrdevkit", "nostr-sdk", version)

    pom {
      name.set("nostr-sdk")
      description.set("Nostr protocol implementation, Relay, RelayPool, high-level client library, NWC client and more.")
      url.set("https://nostrdevkit.org")
      licenses {
          license {
              name.set("MIT")
              url.set("https://nostrdevkit.org/license")
          }
      }
      developers {
          developer {
              id.set("yukibtc")
              name.set("Yuki Kishimoto")
              email.set("yukikishimoto@protonmail.com")
          }
      }
      scm {
          connection.set("scm:git:github.com/nostrdevkit/nostr-sdk-ffi.git")
          developerConnection.set("scm:git:ssh://github.com/nostrdevkit/nostr-sdk-ffi.git")
          url.set("https://github.com/nostrdevkit/nostr-sdk-ffi")
      }
    }
}

publishing {
    publications.withType<MavenPublication>().configureEach {
        artifact(dokkaJavadocJar)
    }
}
