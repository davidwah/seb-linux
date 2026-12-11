use std::env;
use std::path::PathBuf;
use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=cpp/cef_shim.h");
    println!("cargo:rerun-if-changed=cpp/cef_shim.cpp");
    println!("cargo:rerun-if-env-changed=CEF_ROOT");

    let out_dir = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR harus tersedia"));
    let obj_path = out_dir.join("cef_shim.o");
    let lib_path = out_dir.join("libseb_cef_shim.a");

    let mut cmd = Command::new("g++");
    cmd.arg("-std=c++17")
        .arg("-O2")
        .arg("-fPIC")
        .arg("-c")
        .arg("cpp/cef_shim.cpp")
        .arg("-o")
        .arg(&obj_path);

    if let Ok(cef_root) = env::var("CEF_ROOT") {
        let cef_path = PathBuf::from(&cef_root);
        if cef_path.join("include").exists() {
            println!("cargo:rustc-cfg=seb_with_cef");
            cmd.arg("-DSEB_WITH_CEF")
                .arg(format!("-I{}", cef_path.join("include").display()));
            println!("cargo:rustc-link-search=native={}", cef_path.join("Release").display());
            println!("cargo:rustc-link-lib=dylib=cef");
        }
    }

    let status = cmd.status().expect("Gagal menjalankan g++ untuk mengkompilasi cef_shim.cpp");
    assert!(status.success(), "Kompilasi cef_shim.cpp gagal");

    let ar_status = Command::new("ar")
        .arg("rcs")
        .arg(&lib_path)
        .arg(&obj_path)
        .status()
        .expect("Gagal menjalankan ar untuk membuat libseb_cef_shim.a");
    assert!(ar_status.success(), "Pembuatan static library libseb_cef_shim.a gagal");

    println!("cargo:rustc-link-search=native={}", out_dir.display());
    println!("cargo:rustc-link-lib=static=seb_cef_shim");
    println!("cargo:rustc-link-lib=dylib=stdc++");
}
