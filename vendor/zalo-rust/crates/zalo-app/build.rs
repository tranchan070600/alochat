fn main() {
    let target_os = std::env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    println!("cargo:rerun-if-env-changed=ALOCHAT_VERSION");
    println!("cargo:rerun-if-env-changed=ALOCHAT_UPDATER_PUBLIC_KEY");
    let app_version = std::env::var("ALOCHAT_VERSION")
        .unwrap_or_else(|_| env!("CARGO_PKG_VERSION").to_owned());
    let app_version = app_version.trim().trim_start_matches('v');
    let components: Vec<_> = app_version.split('.').collect();
    assert!(
        components.len() == 3 && components.iter().all(|part| {
            !part.is_empty() && part.bytes().all(|c| c.is_ascii_digit()) && part.parse::<u16>().is_ok()
        }),
        "ALOCHAT_VERSION must have three numeric components <= 65535"
    );
    println!("cargo:rustc-env=ALOCHAT_APP_VERSION={app_version}");

    #[cfg(windows)]
    if target_os == "windows" {
        println!("cargo:rerun-if-changed=windows.manifest");
        println!("cargo:rerun-if-changed=assets/zalo_rust.ico");
        let mut resource = winresource::WindowsResource::new();
        resource.set("ProductName", "AloChat");
        resource.set("FileDescription", "AloChat Desktop Client (Rust)");
        resource.set("OriginalFilename", "ZaloRust.exe");
        resource.set("InternalName", "ZaloRust");
        resource.set("CompanyName", "AloChat contributors");
        resource.set("LegalCopyright", "Copyright (c) 2026 PhamTriHien");
        resource.set("FileVersion", app_version);
        resource.set("ProductVersion", app_version);
        let mut version_parts = components.iter().map(|part| part.parse::<u64>().unwrap());
        let file_version = (version_parts.next().unwrap() << 48)
            | (version_parts.next().unwrap() << 32)
            | (version_parts.next().unwrap() << 16);
        resource.set_version_info(winresource::VersionInfo::FILEVERSION, file_version);
        resource.set_version_info(winresource::VersionInfo::PRODUCTVERSION, file_version);
        resource.set_icon("assets/zalo_rust.ico");
        resource.set_manifest_file("windows.manifest");
        resource
            .compile()
            .expect("Windows resources could not be compiled");
    }

    if target_os == "macos" {
        println!("cargo:rerun-if-changed=src/platform/macos_media.m");
        println!("cargo:rerun-if-changed=src/platform/macos_notifications.m");
        let out_dir = std::path::PathBuf::from(
            std::env::var("OUT_DIR").expect("OUT_DIR must be set by Cargo"),
        );
        let obj_path = out_dir.join("macos_media.o");
        let lib_path = out_dir.join("libzalo_macos_media.a");

        let clang = std::env::var("CC").unwrap_or_else(|_| "/usr/bin/clang".to_string());
        let mut compile = std::process::Command::new(&clang);
        compile.args(["-c", "-fobjc-arc", "-O2", "-Wall", "-Wextra"]);
        if let Ok(arch) = std::env::var("CARGO_CFG_TARGET_ARCH") {
            let mac_arch = match arch.as_str() {
                "aarch64" => "arm64",
                other => other,
            };
            compile.args(["-arch", mac_arch]);
        }
        let status = compile
            .arg("src/platform/macos_media.m")
            .arg("-o")
            .arg(&obj_path)
            .status()
            .expect("Failed to invoke clang for macos_media.m");
        assert!(status.success(), "clang failed compiling macos_media.m");

        let notification_obj = out_dir.join("macos_notifications.o");
        let mut notification_compile = std::process::Command::new(&clang);
        notification_compile.args(["-c", "-fobjc-arc", "-fblocks", "-O2", "-Wall", "-Wextra"]);
        if let Ok(arch) = std::env::var("CARGO_CFG_TARGET_ARCH") {
            notification_compile.args(["-arch", if arch == "aarch64" { "arm64" } else { &arch }]);
        }
        let result = notification_compile.arg("src/platform/macos_notifications.m")
            .arg("-o").arg(&notification_obj).status().expect("invoke clang for notifications");
        assert!(result.success(), "clang failed compiling macos_notifications.m");
        let ar_status = std::process::Command::new("/usr/bin/ar")
            .args(["rcs"])
            .arg(&lib_path)
            .arg(&obj_path)
            .arg(&notification_obj)
            .status()
            .expect("Failed to invoke ar for libzalo_macos_media.a");
        assert!(ar_status.success(), "ar failed archiving libzalo_macos_media.a");

        println!("cargo:rustc-link-search=native={}", out_dir.display());
        println!("cargo:rustc-link-lib=static=zalo_macos_media");
        for fw in [
            "AVFoundation",
            "CoreMedia",
            "CoreVideo",
            "CoreGraphics",
            "Foundation",
            "AppKit",
            "UserNotifications",
        ] {
            println!("cargo:rustc-link-lib=framework={fw}");
        }
    }
}
