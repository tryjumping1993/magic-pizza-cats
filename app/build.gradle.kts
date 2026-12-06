plugins {
    id("com.android.application")
}

val signingStore = providers.environmentVariable("MPC_SIGNING_STORE")

android {
    namespace = "com.tryjumping1993.magicpizzacats"
    compileSdk = 36

    defaultConfig {
        applicationId = "com.tryjumping1993.magicpizzacats"
        minSdk = 26
        targetSdk = 36
        versionCode = providers.gradleProperty("versionCode").map(String::toInt).getOrElse(1)
        versionName = providers.gradleProperty("versionName").getOrElse("0.1.0-dev")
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
    implementation("androidx.webkit:webkit:1.12.1")
    implementation("androidx.core:core:1.18.0")

    testImplementation("junit:junit:4.13.2")
    testImplementation("org.json:json:20250517")
}
