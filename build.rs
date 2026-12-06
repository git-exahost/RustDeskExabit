#[cfg(windows)]
fn build_windows() {
    let file = "src/platform/windows.cc";
    let file2 = "src/platform/windows_delete_test_cert.cc";
    let mut build = cc::Build::new();
    if !cfg!(feature = "flutter") {
        build.cpp(true).std("c++17").define("RUSTDESK_SCITER", None);
        println!("cargo:rerun-if-changed=flutter/windows/runner/service_control.h");
    }
    build.file(file).file(file2).compile("windows");
    println!("cargo:rustc-link-lib=WtsApi32");
    println!("cargo:rerun-if-changed={}", file);
    println!("cargo:rerun-if-changed={}", file2);
}

#[cfg(target_os = "macos")]
fn build_mac() {
    let file = "src/platform/macos.mm";
    let mut b = cc::Build::new();
    if let Ok(os_version::OsVersion::MacOS(v)) = os_version::detect() {
        let v = v.version;
        if v.contains("10.14") {
            b.flag("-DNO_InputMonitoringAuthStatus=1");
        }
    }
    b.flag("-std=c++17").file(file).compile("macos");
    println!("cargo:rerun-if-changed={}", file);
}

#[cfg(all(windows, feature = "inline"))]
fn build_manifest() {
    use std::io::Write;
    if std::env::var("PROFILE").unwrap() == "release" {
        let mut res = winres::WindowsResource::new();
        res.set_icon("res/icon.ico")
            .set_language(winapi::um::winnt::MAKELANGID(
                winapi::um::winnt::LANG_ENGLISH,
                winapi::um::winnt::SUBLANG_ENGLISH_US,
            ))
            .set_manifest_file("res/manifest.xml");
        match res.compile() {
            Err(e) => {
                write!(std::io::stderr(), "{}", e).unwrap();
                std::process::exit(1);
            }
            Ok(_) => {}
        }
    }
}

// bionic only exports getifaddrs()/freeifaddrs() from API 24, while the jniLibs
// are built against the API 21 sysroot (flutter/ndk_*.sh). webrtc-util calls
// them, so without this the android link fails on undefined symbols.
fn build_android_ifaddrs() {
    let file = "src/platform/android_ifaddrs.c";
    cc::Build::new().file(file).compile("android_ifaddrs");
    println!("cargo:rerun-if-changed={}", file);
}

fn install_android_deps() {
    let target_os = std::env::var("CARGO_CFG_TARGET_OS").unwrap();
    if target_os != "android" {
        return;
    }
    let mut target_arch = std::env::var("CARGO_CFG_TARGET_ARCH").unwrap();
    if target_arch == "x86_64" {
        target_arch = "x64".to_owned();
    } else if target_arch == "x86" {
        target_arch = "x86".to_owned();
    } else if target_arch == "aarch64" {
        target_arch = "arm64".to_owned();
    } else {
        target_arch = "arm".to_owned();
    }
    let target = format!("{}-android", target_arch);
    let vcpkg_root = std::env::var("VCPKG_ROOT").unwrap();
    let mut path: std::path::PathBuf = vcpkg_root.into();
    if let Ok(vcpkg_root) = std::env::var("VCPKG_INSTALLED_ROOT") {
        path = vcpkg_root.into();
    } else {
        path.push("installed");
    }
    path.push(target);
    println!(
        "cargo:rustc-link-search={}",
        path.join("lib").to_str().unwrap()
    );
    println!("cargo:rustc-link-lib=ndk_compat");
    println!("cargo:rustc-link-lib=c++");
    println!("cargo:rustc-link-lib=OpenSLES");
}

// [EXABIT-START] Generate XOR-obfuscated client-only server/key config in OUT_DIR
fn generate_exabit_secrets() {
    use std::fmt::Write as _;

    println!("cargo:rerun-if-env-changed=EXABIT_ID_SERVER");
    println!("cargo:rerun-if-env-changed=EXABIT_RELAY_SERVER");
    println!("cargo:rerun-if-env-changed=EXABIT_RS_PUB_KEY");

    let is_client_only = std::env::var_os("CARGO_FEATURE_EXABIT_CLIENT_ONLY").is_some();
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(0x9E37_79B9_7F4A_7C15);
    let mut state = nanos ^ ((std::process::id() as u64) << 17) ^ 0xA5A5_5A5A_1234_5678;
    let mut mask = [0u8; 32];
    for b in &mut mask {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        *b = (state & 0xFF) as u8;
        if *b == 0 {
            *b = 0x5D;
        }
    }

    let format_bytes = |bytes: &[u8]| -> String {
        let mut s = String::from("&[");
        for (i, b) in bytes.iter().enumerate() {
            if i > 0 {
                s.push_str(", ");
            }
            let _ = write!(s, "0x{:02X}", b);
        }
        s.push(']');
        s
    };

    let encode_var = |name: &str| -> String {
        if !is_client_only {
            return "&[]".to_owned();
        }
        match std::env::var(name) {
            Ok(v) if !v.trim().is_empty() => {
                let enc: Vec<u8> = v
                    .trim()
                    .as_bytes()
                    .iter()
                    .enumerate()
                    .map(|(i, b)| b ^ mask[i % mask.len()])
                    .collect();
                format_bytes(&enc)
            }
            _ => "&[]".to_owned(),
        }
    };

    let id_enc = encode_var("EXABIT_ID_SERVER");
    let relay_enc = encode_var("EXABIT_RELAY_SERVER");
    let key_enc = encode_var("EXABIT_RS_PUB_KEY");
    let mask_lit = format_bytes(&mask);

    let code = format!(
        "const EXABIT_SECRET_MASK: &[u8] = {mask_lit};\n\
         const EXABIT_ID_SERVER_ENC: &[u8] = {id_enc};\n\
         const EXABIT_RELAY_SERVER_ENC: &[u8] = {relay_enc};\n\
         const EXABIT_RS_PUB_KEY_ENC: &[u8] = {key_enc};\n\
         fn decode_exabit_secret(enc: &[u8]) -> Option<String> {{\n\
             if enc.is_empty() {{ return None; }}\n\
             let bytes: Vec<u8> = enc.iter().enumerate().map(|(i, b)| b ^ EXABIT_SECRET_MASK[i % EXABIT_SECRET_MASK.len()]).collect();\n\
             String::from_utf8(bytes).ok().filter(|s| !s.is_empty())\n\
         }}\n\
         pub fn exabit_id_server() -> Option<String> {{ decode_exabit_secret(EXABIT_ID_SERVER_ENC) }}\n\
         pub fn exabit_relay_server() -> Option<String> {{ decode_exabit_secret(EXABIT_RELAY_SERVER_ENC) }}\n\
         pub fn exabit_rs_pub_key() -> Option<String> {{ decode_exabit_secret(EXABIT_RS_PUB_KEY_ENC) }}\n"
    );

    let out_dir = std::env::var("OUT_DIR").unwrap();
    let dest = std::path::Path::new(&out_dir).join("exabit_secrets.rs");
    std::fs::write(dest, code).unwrap();
}
// [EXABIT-END]

fn main() {
    generate_exabit_secrets();
    hbb_common::gen_version();
    install_android_deps();
    #[cfg(all(windows, feature = "inline"))]
    build_manifest();
    #[cfg(windows)]
    build_windows();
    let target_os = std::env::var("CARGO_CFG_TARGET_OS").unwrap();
    if target_os == "macos" {
        #[cfg(target_os = "macos")]
        build_mac();
        println!("cargo:rustc-link-lib=framework=ApplicationServices");
    }
    if target_os == "android" {
        build_android_ifaddrs();
    }
    println!("cargo:rerun-if-changed=build.rs");
}
