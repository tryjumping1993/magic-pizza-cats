plugins {
    id("com.android.application")
}

val signingStore = providers.environmentVariable("MPC_SIGNING_STORE")
val resolvedVersionName = providers.gradleProperty("versionName").getOrElse("0.1.0-dev")
val resolvedVersionCode = providers.gradleProperty("versionCode").map(String::toInt).getOrElse(1)
val rustTargets = providers.gradleProperty("rustTargets").getOrElse("arm64-v8a,x86_64")
    .split(",")
    .map(String::trim)
    .filter(String::isNotEmpty)

val debugJniDir = project.layout.projectDirectory.dir("build/rustJniLibs/debug").asFile
val releaseJniDir = project.layout.projectDirectory.dir("build/rustJniLibs/release").asFile

android {
    namespace = "com.tryjumping1993.magicpizzacats"
    compileSdk = 36

    defaultConfig {
        applicationId = "com.tryjumping1993.magicpizzacats"
        minSdk = 26
        targetSdk = 36
        versionCode = resolvedVersionCode
        versionName = resolvedVersionName
    }

    sourceSets {
        getByName("debug") {
            jniLibs.directories.add("build/rustJniLibs/debug")
        }
        getByName("release") {
            jniLibs.directories.add("build/rustJniLibs/release")
        }
    }

    signingConfigs {
        if (signingStore.isPresent) {
            create("release") {
                storeFile = file(signingStore.get())
                storePassword = providers.environmentVariable("MPC_SIGNING_STORE_PASSWORD").get()
                keyAlias = providers.environmentVariable("MPC_SIGNING_KEY_ALIAS").get()
                keyPassword = providers.environmentVariable("MPC_SIGNING_KEY_PASSWORD").get()
            }
        }
    }

    buildTypes {
        release {
            signingConfig = signingConfigs.findByName("release")
        }
    }
}

dependencies {
    implementation("androidx.core:core:1.18.0")
}

fun registerRustBuildTask(name: String, release: Boolean, outDir: File) =
    tasks.register<Exec>(name) {
        workingDir = rootProject.projectDir
        val cargoCmd = if (System.getProperty("os.name").lowercase().contains("win")) "cargo.exe" else "cargo"
        val args = mutableListOf(cargoCmd, "ndk", "-P", "26", "-o", outDir.absolutePath)
        for (abi in rustTargets) {
            args.add("-t")
            args.add(abi)
        }
        args.addAll(listOf("build", "--lib"))
        if (release) {
            args.add("--release")
        }
        commandLine(args)
        environment("MPC_VERSION_NAME", resolvedVersionName)
        environment("MPC_VERSION_CODE", resolvedVersionCode.toString())
        environment("MPC_RELEASE_BUILD", if (release) "1" else "0")
        doFirst {
            outDir.mkdirs()
        }
    }

val buildRustDebug = registerRustBuildTask("buildRustDebug", release = false, outDir = debugJniDir)
val buildRustRelease = registerRustBuildTask("buildRustRelease", release = true, outDir = releaseJniDir)

tasks.matching { it.name == "mergeDebugJniLibFolders" }.configureEach {
    dependsOn(buildRustDebug)
}
tasks.matching { it.name == "mergeReleaseJniLibFolders" }.configureEach {
    dependsOn(buildRustRelease)
}
