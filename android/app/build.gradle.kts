import org.gradle.api.tasks.Exec
import org.jetbrains.kotlin.gradle.dsl.JvmTarget
import java.io.File

plugins {
    id("com.android.application")
    id("org.jetbrains.kotlin.android")
}

android {
    namespace = "com.liuchong.mbti"
    compileSdk = 35
    ndkVersion = "29.0.14206865"

    defaultConfig {
        applicationId = "com.liuchong.mbti"
        minSdk = 26
        targetSdk = 35
        versionCode = 1
        versionName = "1.0.0"
        val cloudBaseUrl = (project.findProperty("MBTI_CLOUD_BASE_URL") as? String)
            ?: System.getenv("MBTI_CLOUD_BASE_URL")
            ?: ""
        val escapedCloud = cloudBaseUrl.replace("\\", "\\\\").replace("\"", "\\\"")
        buildConfigField("String", "MBTI_CLOUD_BASE_URL", "\"$escapedCloud\"")
        testInstrumentationRunner = "androidx.test.runner.AndroidJUnitRunner"
    }

    buildFeatures {
        buildConfig = true
    }

    val releaseKeystorePath = System.getenv("MBTI_KEYSTORE_PATH")?.takeIf { it.isNotBlank() }
    val releaseKeystoreFile = releaseKeystorePath?.let { File(it) }?.takeIf { it.isFile }
    signingConfigs {
        if (releaseKeystoreFile != null) {
            create("release") {
                storeFile = releaseKeystoreFile
                storePassword = System.getenv("MBTI_KEYSTORE_PASSWORD") ?: ""
                keyAlias = System.getenv("MBTI_KEY_ALIAS") ?: ""
                keyPassword = System.getenv("MBTI_KEY_PASSWORD") ?: ""
            }
        }
    }

    buildTypes {
        release {
            isMinifyEnabled = false
            proguardFiles(getDefaultProguardFile("proguard-android-optimize.txt"), "proguard-rules.pro")
            if (releaseKeystoreFile != null) {
                signingConfig = signingConfigs.getByName("release")
            }
        }
    }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }
    testOptions { animationsDisabled = true }
}

kotlin {
    compilerOptions {
        jvmTarget.set(JvmTarget.JVM_17)
    }
}

val rustOutput = layout.projectDirectory.dir("src/main/jniLibs")
val buildRust by tasks.registering(Exec::class) {
    workingDir(rootProject.projectDir.parentFile)
    commandLine(
        "cargo", "ndk",
        "-t", "arm64-v8a",
        "-t", "x86_64",
        "-o", rustOutput.asFile.absolutePath,
        "build", "--release",
        "--no-default-features", "--features", "client-sync"
    )
    inputs.files(fileTree(rootProject.projectDir.parentFile.resolve("src")))
    inputs.files(fileTree(rootProject.projectDir.parentFile.resolve("assets")))
    inputs.file(rootProject.projectDir.parentFile.resolve("Cargo.toml"))
    outputs.dir(rustOutput)
}

tasks.matching { it.name == "mergeDebugJniLibFolders" || it.name == "mergeReleaseJniLibFolders" }
    .configureEach { dependsOn(buildRust) }

dependencies {
    implementation("androidx.core:core-ktx:1.15.0")

    testImplementation("junit:junit:4.13.2")

    androidTestImplementation("androidx.test:runner:1.6.1")
    androidTestImplementation("androidx.test:rules:1.6.1")
    androidTestImplementation("androidx.test.ext:junit:1.2.1")
    androidTestImplementation("androidx.test.espresso:espresso-core:3.6.1")
    androidTestImplementation("androidx.test.uiautomator:uiautomator:2.3.0")
}
