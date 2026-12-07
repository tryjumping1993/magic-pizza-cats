use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use android_activity::{AndroidApp, WindowManagerFlags};
use jni::objects::{JByteArray, JClass, JObject, JObjectArray, JString, JValue};
use jni::{JNIEnv, JavaVM};

use crate::platform::InstallOutcome;

static ANDROID_APP: OnceLock<AndroidApp> = OnceLock::new();

// Android SDK constants
const FLAG_KEEP_SCREEN_ON: i32 = 0x0000_0080;
const SYSTEM_UI_FLAG_FULLSCREEN: i32 = 0x0000_0004;
const SYSTEM_UI_FLAG_HIDE_NAVIGATION: i32 = 0x0000_0002;
const SYSTEM_UI_FLAG_IMMERSIVE_STICKY: i32 = 0x0000_1000;
const BEHAVIOR_SHOW_TRANSIENT_BARS_BY_SWIPE: i32 = 2;
const FLAG_DEBUGGABLE: i32 = 0x0000_0002;
const GET_SIGNATURES: i32 = 0x0000_0040;
const GET_SIGNING_CERTIFICATES: i32 = 0x0800_0000;
const FLAG_GRANT_READ_URI_PERMISSION: i32 = 0x0000_0001;

macro_rules! jni_try {
    ($env:expr, $call:expr) => {{
        let res = $call;
        jni_check($env, res)
    }};
}

/// Registers the `AndroidApp` handle once during `android_main`.
pub fn init_android(app: AndroidApp) {
    let _ = ANDROID_APP.set(app);
}

/// Returns the stored `AndroidApp`, if initialized.
pub fn android_app() -> Option<&'static AndroidApp> {
    ANDROID_APP.get()
}

/// Returns Android internal files directory (`Context.getFilesDir()`).
pub fn internal_data_dir() -> PathBuf {
    ANDROID_APP
        .get()
        .and_then(|app| app.internal_data_path())
        .unwrap_or_else(|| PathBuf::from("."))
}

/// Returns Android internal cache directory (`Context.getCacheDir()`), matching `update_paths.xml`.
pub fn cache_dir() -> PathBuf {
    if let Ok(path) = with_jni(|env, activity| {
        let dir_obj = jni_try!(
            env,
            env.call_method(activity, "getCacheDir", "()Ljava/io/File;", &[])
        )?
        .l()
        .map_err(|e| e.to_string())?;
        if dir_obj.is_null() {
            return Err("getCacheDir returned null".into());
        }
        let path_obj = jni_try!(
            env,
            env.call_method(&dir_obj, "getAbsolutePath", "()Ljava/lang/String;", &[])
        )?
        .l()
        .map_err(|e| e.to_string())?;
        let path_str = jstring_to_rust(env, JString::from(path_obj))?;
        Ok(PathBuf::from(path_str))
    }) {
        return path;
    }

    let data = internal_data_dir();
    if data.file_name().and_then(|s| s.to_str()) == Some("files") {
        if let Some(parent) = data.parent() {
            return parent.join("cache");
        }
    }
    data.join("cache")
}

/// Configures `FLAG_KEEP_SCREEN_ON` and immersive sticky system bars on the Java UI thread.
pub fn configure_window() {
    let Some(app) = ANDROID_APP.get().cloned() else {
        return;
    };

    app.set_window_flags(
        WindowManagerFlags::KEEP_SCREEN_ON | WindowManagerFlags::FULLSCREEN,
        WindowManagerFlags::empty(),
    );

    app.run_on_java_main_thread(Box::new(move || {
        let _ = with_jni(|env, activity| {
            let window = jni_try!(
                env,
                env.call_method(activity, "getWindow", "()Landroid/view/Window;", &[])
            )?
            .l()
            .map_err(|e| e.to_string())?;
            if window.is_null() {
                return Ok(());
            }

            let _ = jni_try!(
                env,
                env.call_method(
                    &window,
                    "addFlags",
                    "(I)V",
                    &[JValue::Int(FLAG_KEEP_SCREEN_ON)],
                )
            );

            let sdk = AndroidApp::sdk_version();
            if sdk >= 30 {
                if let Ok(val) = jni_try!(
                    env,
                    env.call_method(
                        &window,
                        "getInsetsController",
                        "()Landroid/view/WindowInsetsController;",
                        &[],
                    )
                ) {
                    if let Ok(controller) = val.l() {
                        if !controller.is_null() {
                            let _ = jni_try!(
                                env,
                                env.call_method(
                                    &controller,
                                    "setSystemBarsBehavior",
                                    "(I)V",
                                    &[JValue::Int(BEHAVIOR_SHOW_TRANSIENT_BARS_BY_SWIPE)],
                                )
                            );
                            if let Ok(types_val) = jni_try!(
                                env,
                                env.call_static_method(
                                    "android/view/WindowInsets$Type",
                                    "systemBars",
                                    "()I",
                                    &[],
                                )
                            ) {
                                if let Ok(types) = types_val.i() {
                                    let _ = jni_try!(
                                        env,
                                        env.call_method(
                                            &controller,
                                            "hide",
                                            "(I)V",
                                            &[JValue::Int(types)],
                                        )
                                    );
                                }
                            }
                        }
                    }
                }
            } else if let Ok(val) = jni_try!(
                env,
                env.call_method(&window, "getDecorView", "()Landroid/view/View;", &[])
            ) {
                if let Ok(decor) = val.l() {
                    if !decor.is_null() {
                        let flags = SYSTEM_UI_FLAG_FULLSCREEN
                            | SYSTEM_UI_FLAG_HIDE_NAVIGATION
                            | SYSTEM_UI_FLAG_IMMERSIVE_STICKY;
                        let _ = jni_try!(
                            env,
                            env.call_method(
                                &decor,
                                "setSystemUiVisibility",
                                "(I)V",
                                &[JValue::Int(flags)],
                            )
                        );
                    }
                }
            }

            Ok(())
        });
    }));
}

/// Verifies a downloaded update APK against the installed package using Android's `PackageManager`,
/// matching `ReleaseUpdater.kt` L150-162:
/// - package name matches installed package
/// - `longVersionCode == expected_version_code` and `> installed_code`
/// - `versionName == expected_version_name`
/// - `FLAG_DEBUGGABLE` is not set
/// - signing certificate set is non-empty and matches the installed package signers
pub fn verify_apk_signature(
    apk_path: &Path,
    expected_version_code: u64,
    expected_version_name: &str,
    installed_code: u64,
) -> Result<(), String> {
    let apk_str = apk_path
        .to_str()
        .ok_or_else(|| "APK path is not valid UTF-8".to_string())?
        .to_string();
    let expected_name = expected_version_name.to_string();

    with_jni(|env, activity| {
        let sdk = AndroidApp::sdk_version();
        let sig_flags = if sdk >= 28 {
            GET_SIGNING_CERTIFICATES
        } else {
            GET_SIGNATURES
        };

        let pm = jni_try!(
            env,
            env.call_method(
                activity,
                "getPackageManager",
                "()Landroid/content/pm/PackageManager;",
                &[],
            )
        )?
        .l()
        .map_err(|e| e.to_string())?;

        let pkg_name_obj = jni_try!(
            env,
            env.call_method(activity, "getPackageName", "()Ljava/lang/String;", &[])
        )?
        .l()
        .map_err(|e| e.to_string())?;
        let installed_pkg_name = jstring_to_rust(env, JString::from(pkg_name_obj))?;

        let j_pkg_name = jni_try!(env, env.new_string(&installed_pkg_name))?;
        let installed_info = jni_try!(
            env,
            env.call_method(
                &pm,
                "getPackageInfo",
                "(Ljava/lang/String;I)Landroid/content/pm/PackageInfo;",
                &[JValue::Object(&j_pkg_name), JValue::Int(sig_flags)],
            )
        )?
        .l()
        .map_err(|e| e.to_string())?;
        if installed_info.is_null() {
            return Err("Could not inspect installed package".into());
        }

        let j_apk_path = jni_try!(env, env.new_string(&apk_str))?;
        let candidate = jni_try!(
            env,
            env.call_method(
                &pm,
                "getPackageArchiveInfo",
                "(Ljava/lang/String;I)Landroid/content/pm/PackageInfo;",
                &[JValue::Object(&j_apk_path), JValue::Int(sig_flags)],
            )
        )?
        .l()
        .map_err(|e| e.to_string())?;
        if candidate.is_null() {
            return Err("Invalid update APK".into());
        }

        let cand_pkg_obj = jni_try!(
            env,
            env.get_field(&candidate, "packageName", "Ljava/lang/String;")
        )?
        .l()
        .map_err(|e| e.to_string())?;
        if cand_pkg_obj.is_null() {
            return Err("Missing update package name".into());
        }
        let cand_pkg_name = jstring_to_rust(env, JString::from(cand_pkg_obj))?;

        let cand_ver_obj = jni_try!(
            env,
            env.get_field(&candidate, "versionName", "Ljava/lang/String;")
        )?
        .l()
        .map_err(|e| e.to_string())?;
        let cand_ver_name = if cand_ver_obj.is_null() {
            String::new()
        } else {
            jstring_to_rust(env, JString::from(cand_ver_obj))?
        };

        let cand_code = package_version_code(env, &candidate, sdk)?;
        let installed_pkg_code = package_version_code(env, &installed_info, sdk)?;
        let effective_installed = installed_code.max(installed_pkg_code);

        let app_info = jni_try!(
            env,
            env.get_field(
                &candidate,
                "applicationInfo",
                "Landroid/content/pm/ApplicationInfo;",
            )
        )?
        .l()
        .map_err(|e| e.to_string())?;
        if app_info.is_null() {
            return Err("Missing update app metadata".into());
        }
        let app_flags = jni_try!(env, env.get_field(&app_info, "flags", "I"))?
            .i()
            .map_err(|e| e.to_string())?;

        let existing_signers = package_signers(env, &installed_info, sdk)?;
        let candidate_signers = package_signers(env, &candidate, sdk)?;

        if cand_pkg_name != installed_pkg_name
            || cand_code != expected_version_code
            || cand_ver_name != expected_name
            || cand_code <= effective_installed
            || (app_flags & FLAG_DEBUGGABLE) != 0
            || existing_signers.is_empty()
            || candidate_signers != existing_signers
        {
            return Err("APK does not match the installed release".into());
        }

        Ok(())
    })
}

/// Launches the Android package installer for `apk_path`, or opens the unknown-app-sources
/// permission screen if the app is not yet permitted to request package installs.
pub fn request_apk_install(apk_path: &Path) -> InstallOutcome {
    let Some(apk_str) = apk_path.to_str() else {
        return InstallOutcome::Failed;
    };

    let result = with_jni(|env, activity| {
        let pm = jni_try!(
            env,
            env.call_method(
                activity,
                "getPackageManager",
                "()Landroid/content/pm/PackageManager;",
                &[],
            )
        )?
        .l()
        .map_err(|e| e.to_string())?;

        let pkg_obj = jni_try!(
            env,
            env.call_method(activity, "getPackageName", "()Ljava/lang/String;", &[])
        )?
        .l()
        .map_err(|e| e.to_string())?;
        let pkg_name = jstring_to_rust(env, JString::from(pkg_obj))?;

        let can_install = jni_try!(
            env,
            env.call_method(&pm, "canRequestPackageInstalls", "()Z", &[])
        )?
        .z()
        .map_err(|e| e.to_string())?;

        if !can_install {
            let action = jni_try!(
                env,
                env.new_string("android.settings.MANAGE_UNKNOWN_APP_SOURCES")
            )?;
            let pkg_uri_str = jni_try!(env, env.new_string(format!("package:{pkg_name}")))?;
            let uri = jni_try!(
                env,
                env.call_static_method(
                    "android/net/Uri",
                    "parse",
                    "(Ljava/lang/String;)Landroid/net/Uri;",
                    &[JValue::Object(&pkg_uri_str)],
                )
            )?
            .l()
            .map_err(|e| e.to_string())?;

            let intent = jni_try!(
                env,
                env.new_object(
                    "android/content/Intent",
                    "(Ljava/lang/String;Landroid/net/Uri;)V",
                    &[JValue::Object(&action), JValue::Object(&uri)],
                )
            )?;

            jni_try!(
                env,
                env.call_method(
                    activity,
                    "startActivity",
                    "(Landroid/content/Intent;)V",
                    &[JValue::Object(&intent)],
                )
            )?;
            return Ok(InstallOutcome::PermissionNeeded);
        }

        let j_apk_path = jni_try!(env, env.new_string(apk_str))?;
        let file = jni_try!(
            env,
            env.new_object(
                "java/io/File",
                "(Ljava/lang/String;)V",
                &[JValue::Object(&j_apk_path)],
            )
        )?;

        let authority = jni_try!(env, env.new_string(format!("{pkg_name}.updates")))?;

        // Load FileProvider via the Activity's class loader so this succeeds on worker threads too.
        let class_loader = jni_try!(
            env,
            env.call_method(
                activity,
                "getClassLoader",
                "()Ljava/lang/ClassLoader;",
                &[],
            )
        )?
        .l()
        .map_err(|e| e.to_string())?;
        let fp_name = jni_try!(env, env.new_string("androidx.core.content.FileProvider"))?;
        let fp_class_obj = jni_try!(
            env,
            env.call_method(
                &class_loader,
                "loadClass",
                "(Ljava/lang/String;)Ljava/lang/Class;",
                &[JValue::Object(&fp_name)],
            )
        )?
        .l()
        .map_err(|e| e.to_string())?;
        let fp_class = JClass::from(fp_class_obj);

        let uri = jni_try!(
            env,
            env.call_static_method(
                fp_class,
                "getUriForFile",
                "(Landroid/content/Context;Ljava/lang/String;Ljava/io/File;)Landroid/net/Uri;",
                &[
                    JValue::Object(activity),
                    JValue::Object(&authority),
                    JValue::Object(&file),
                ],
            )
        )?
        .l()
        .map_err(|e| e.to_string())?;

        let action = jni_try!(
            env,
            env.new_string("android.intent.action.INSTALL_PACKAGE")
        )?;
        let intent = jni_try!(
            env,
            env.new_object(
                "android/content/Intent",
                "(Ljava/lang/String;Landroid/net/Uri;)V",
                &[JValue::Object(&action), JValue::Object(&uri)],
            )
        )?;
        let _ = jni_try!(
            env,
            env.call_method(
                &intent,
                "addFlags",
                "(I)Landroid/content/Intent;",
                &[JValue::Int(FLAG_GRANT_READ_URI_PERMISSION)],
            )
        )?;

        jni_try!(
            env,
            env.call_method(
                activity,
                "startActivity",
                "(Landroid/content/Intent;)V",
                &[JValue::Object(&intent)],
            )
        )?;

        Ok(InstallOutcome::Started)
    });

    match result {
        Ok(outcome) => outcome,
        Err(err) => {
            log::warn!("Android APK install request failed: {err}");
            InstallOutcome::Failed
        }
    }
}

/// Best-effort toggle of the Android soft keyboard via `InputMethodManager`. Never panics.
pub fn show_soft_keyboard(show: bool) {
    let Some(app) = ANDROID_APP.get().cloned() else {
        return;
    };

    if show {
        app.show_soft_input(false);
    } else {
        app.hide_soft_input(false);
    }

    app.run_on_java_main_thread(Box::new(move || {
        let _ = with_jni(|env, activity| {
            let service_name = jni_try!(env, env.new_string("input_method"))?;
            let imm = jni_try!(
                env,
                env.call_method(
                    activity,
                    "getSystemService",
                    "(Ljava/lang/String;)Ljava/lang/Object;",
                    &[JValue::Object(&service_name)],
                )
            )?
            .l()
            .map_err(|e| e.to_string())?;
            if imm.is_null() {
                return Ok(());
            }

            let window = jni_try!(
                env,
                env.call_method(activity, "getWindow", "()Landroid/view/Window;", &[])
            )?
            .l()
            .map_err(|e| e.to_string())?;
            if window.is_null() {
                return Ok(());
            }

            let decor = jni_try!(
                env,
                env.call_method(&window, "getDecorView", "()Landroid/view/View;", &[])
            )?
            .l()
            .map_err(|e| e.to_string())?;
            if decor.is_null() {
                return Ok(());
            }

            if show {
                let _ = jni_try!(
                    env,
                    env.call_method(
                        &imm,
                        "showSoftInput",
                        "(Landroid/view/View;I)Z",
                        &[JValue::Object(&decor), JValue::Int(0)],
                    )
                );
            } else {
                let token = jni_try!(
                    env,
                    env.call_method(&decor, "getWindowToken", "()Landroid/os/IBinder;", &[])
                )?
                .l()
                .map_err(|e| e.to_string())?;
                if !token.is_null() {
                    let _ = jni_try!(
                        env,
                        env.call_method(
                            &imm,
                            "hideSoftInputFromWindow",
                            "(Landroid/os/IBinder;I)Z",
                            &[JValue::Object(&token), JValue::Int(0)],
                        )
                    );
                }
            }
            Ok(())
        });
    }));
}

/// Best-effort read from the Android `ClipboardManager`. Never panics.
pub fn get_clipboard() -> Option<String> {
    with_jni(|env, activity| {
        let service_name = jni_try!(env, env.new_string("clipboard"))?;
        let cm = jni_try!(
            env,
            env.call_method(
                activity,
                "getSystemService",
                "(Ljava/lang/String;)Ljava/lang/Object;",
                &[JValue::Object(&service_name)],
            )
        )?
        .l()
        .map_err(|e| e.to_string())?;
        if cm.is_null() {
            return Err("ClipboardManager unavailable".into());
        }

        let has_clip = jni_try!(env, env.call_method(&cm, "hasPrimaryClip", "()Z", &[]))?
            .z()
            .map_err(|e| e.to_string())?;
        if !has_clip {
            return Err("No primary clip".into());
        }

        let clip = jni_try!(
            env,
            env.call_method(&cm, "getPrimaryClip", "()Landroid/content/ClipData;", &[])
        )?
        .l()
        .map_err(|e| e.to_string())?;
        if clip.is_null() {
            return Err("Primary clip is null".into());
        }

        let count = jni_try!(env, env.call_method(&clip, "getItemCount", "()I", &[]))?
            .i()
            .map_err(|e| e.to_string())?;
        if count <= 0 {
            return Err("Empty clipboard".into());
        }

        let item = jni_try!(
            env,
            env.call_method(
                &clip,
                "getItemAt",
                "(I)Landroid/content/ClipData$Item;",
                &[JValue::Int(0)],
            )
        )?
        .l()
        .map_err(|e| e.to_string())?;
        if item.is_null() {
            return Err("Clipboard item is null".into());
        }

        let seq = jni_try!(
            env,
            env.call_method(
                &item,
                "coerceToText",
                "(Landroid/content/Context;)Ljava/lang/CharSequence;",
                &[JValue::Object(activity)],
            )
        )?
        .l()
        .map_err(|e| e.to_string())?;
        if seq.is_null() {
            return Err("Clipboard text is null".into());
        }

        let str_obj = jni_try!(
            env,
            env.call_method(&seq, "toString", "()Ljava/lang/String;", &[])
        )?
        .l()
        .map_err(|e| e.to_string())?;

        jstring_to_rust(env, JString::from(str_obj))
    })
    .ok()
}

/// Best-effort write to the Android `ClipboardManager`. Never panics.
pub fn set_clipboard(text: &str) -> bool {
    let text_owned = text.to_string();
    with_jni(|env, activity| {
        let service_name = jni_try!(env, env.new_string("clipboard"))?;
        let cm = jni_try!(
            env,
            env.call_method(
                activity,
                "getSystemService",
                "(Ljava/lang/String;)Ljava/lang/Object;",
                &[JValue::Object(&service_name)],
            )
        )?
        .l()
        .map_err(|e| e.to_string())?;
        if cm.is_null() {
            return Err("ClipboardManager unavailable".into());
        }

        let label = jni_try!(env, env.new_string("MagicPizzaCats"))?;
        let j_text = jni_try!(env, env.new_string(&text_owned))?;
        let clip = jni_try!(
            env,
            env.call_static_method(
                "android/content/ClipData",
                "newPlainText",
                "(Ljava/lang/CharSequence;Ljava/lang/CharSequence;)Landroid/content/ClipData;",
                &[JValue::Object(&label), JValue::Object(&j_text)],
            )
        )?
        .l()
        .map_err(|e| e.to_string())?;
        if clip.is_null() {
            return Err("ClipData.newPlainText returned null".into());
        }

        jni_try!(
            env,
            env.call_method(
                &cm,
                "setPrimaryClip",
                "(Landroid/content/ClipData;)V",
                &[JValue::Object(&clip)],
            )
        )?;
        Ok(())
    })
    .is_ok()
}

fn package_version_code(
    env: &mut JNIEnv<'_>,
    pkg_info: &JObject<'_>,
    sdk: i32,
) -> Result<u64, String> {
    let raw = if sdk >= 28 {
        jni_try!(env, env.call_method(pkg_info, "getLongVersionCode", "()J", &[]))?
            .j()
            .map_err(|e| e.to_string())?
    } else {
        i64::from(
            jni_try!(env, env.get_field(pkg_info, "versionCode", "I"))?
                .i()
                .map_err(|e| e.to_string())?,
        )
    };
    u64::try_from(raw).map_err(|_| "Negative package versionCode".into())
}

fn package_signers(
    env: &mut JNIEnv<'_>,
    pkg_info: &JObject<'_>,
    sdk: i32,
) -> Result<BTreeSet<Vec<u8>>, String> {
    let sig_array_obj = if sdk >= 28 {
        let signing_info = jni_try!(
            env,
            env.get_field(pkg_info, "signingInfo", "Landroid/content/pm/SigningInfo;")
        )?
        .l()
        .map_err(|e| e.to_string())?;
        if signing_info.is_null() {
            return Ok(BTreeSet::new());
        }
        jni_try!(
            env,
            env.call_method(
                &signing_info,
                "getApkContentsSigners",
                "()[Landroid/content/pm/Signature;",
                &[],
            )
        )?
        .l()
        .map_err(|e| e.to_string())?
    } else {
        jni_try!(
            env,
            env.get_field(pkg_info, "signatures", "[Landroid/content/pm/Signature;")
        )?
        .l()
        .map_err(|e| e.to_string())?
    };

    if sig_array_obj.is_null() {
        return Ok(BTreeSet::new());
    }

    let sig_array = JObjectArray::from(sig_array_obj);
    let len = jni_try!(env, env.get_array_length(&sig_array))?;
    let mut signers = BTreeSet::new();

    for idx in 0..len {
        let sig_obj = jni_try!(env, env.get_object_array_element(&sig_array, idx))?;
        if sig_obj.is_null() {
            continue;
        }
        let bytes_obj = jni_try!(env, env.call_method(&sig_obj, "toByteArray", "()[B", &[]))?
            .l()
            .map_err(|e| e.to_string())?;
        if bytes_obj.is_null() {
            continue;
        }
        let bytes = jni_try!(env, env.convert_byte_array(JByteArray::from(bytes_obj)))?;
        signers.insert(bytes);
    }

    Ok(signers)
}

fn with_jni<T, F>(f: F) -> Result<T, String>
where
    F: FnOnce(&mut JNIEnv<'_>, &JObject<'_>) -> Result<T, String>,
{
    let app = ANDROID_APP
        .get()
        .ok_or_else(|| "AndroidApp not initialized".to_string())?;
    let vm_ptr = app.vm_as_ptr().cast::<jni::sys::JavaVM>();
    let activity_ptr = app.activity_as_ptr() as jni::sys::jobject;
    if vm_ptr.is_null() || activity_ptr.is_null() {
        return Err("Null JVM or Activity pointer".into());
    }

    let vm = unsafe { JavaVM::from_raw(vm_ptr) }.map_err(|e| format!("JavaVM::from_raw: {e}"))?;
    let mut env = vm
        .attach_current_thread()
        .map_err(|e| format!("attach_current_thread: {e}"))?;

    // SAFETY: `activity_ptr` is an unowned global reference owned by `AndroidApp`.
    // In `jni` 0.21, `JObject::from_raw` does not release the reference on drop.
    let activity = unsafe { JObject::from_raw(activity_ptr) };

    let res = f(&mut env, &activity);
    clear_pending_exception(&env);
    res
}

fn jni_check<T>(env: &JNIEnv<'_>, res: jni::errors::Result<T>) -> Result<T, String> {
    let had_exc = clear_pending_exception(env);
    match res {
        Ok(val) if !had_exc => Ok(val),
        Ok(_) => Err("Java exception thrown".into()),
        Err(err) => Err(err.to_string()),
    }
}

fn clear_pending_exception(env: &JNIEnv<'_>) -> bool {
    match env.exception_check() {
        Ok(true) => {
            let _ = env.exception_clear();
            true
        }
        _ => false,
    }
}

fn jstring_to_rust(env: &mut JNIEnv<'_>, jstr: JString<'_>) -> Result<String, String> {
    if jstr.is_null() {
        return Err("Null Java String".into());
    }
    let converted = env.get_string(&jstr).map(String::from);
    jni_check(env, converted)
}
