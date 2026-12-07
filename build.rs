fn main() {
    println!("cargo:rerun-if-env-changed=MPC_VERSION_NAME");
    println!("cargo:rerun-if-env-changed=MPC_VERSION_CODE");
    println!("cargo:rerun-if-env-changed=MPC_RELEASE_BUILD");

    let version_name = std::env::var("MPC_VERSION_NAME")
        .unwrap_or_else(|_| format!("{}-dev", std::env::var("CARGO_PKG_VERSION").unwrap_or_else(|_| "0.1.0".into())));
    let version_code = std::env::var("MPC_VERSION_CODE").unwrap_or_else(|_| "1".into());
    let release_build = std::env::var("MPC_RELEASE_BUILD").unwrap_or_else(|_| "0".into());

    println!("cargo:rustc-env=MPC_VERSION_NAME={version_name}");
    println!("cargo:rustc-env=MPC_VERSION_CODE={version_code}");
    println!("cargo:rustc-env=MPC_RELEASE_BUILD={release_build}");

    #[cfg(target_os = "windows")]
    {
        if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
            let mut res = winresource::WindowsResource::new();
            let ico = std::path::Path::new("assets/icon/magic-pizza-cats.ico");
            if ico.is_file() {
                res.set_icon(ico.to_str().unwrap());
            }
            res.set("ProductName", "Magic Pizza Cats");
            res.set("FileDescription", "Magic Pizza Cats");
            res.set("ProductVersion", &version_name);
            let _ = res.compile();
        }
    }
}
