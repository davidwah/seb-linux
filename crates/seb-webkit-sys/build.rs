use std::env;
use std::path::PathBuf;
use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=cpp/webkit_shim.h");
    println!("cargo:rerun-if-changed=cpp/webkit_shim.cpp");

    let out_dir = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR harus tersedia"));
    let obj_path = out_dir.join("webkit_shim.o");
    let lib_path = out_dir.join("libseb_webkit_shim.a");

    let status = Command::new("g++")
        .arg("-std=c++17")
        .arg("-O2")
        .arg("-fPIC")
        .arg("-c")
        .arg("cpp/webkit_shim.cpp")
        .arg("-o")
        .arg(&obj_path)
        .status()
        .expect("Gagal menjalankan g++ untuk mengkompilasi webkit_shim.cpp");
    assert!(status.success(), "Kompilasi webkit_shim.cpp gagal");

    let ar_status = Command::new("ar")
        .arg("rcs")
        .arg(&lib_path)
        .arg(&obj_path)
        .status()
        .expect("Gagal menjalankan ar untuk membuat libseb_webkit_shim.a");
    assert!(ar_status.success(), "Pembuatan static library libseb_webkit_shim.a gagal");

    println!("cargo:rustc-link-search=native={}", out_dir.display());
    println!("cargo:rustc-link-lib=static=seb_webkit_shim");
    println!("cargo:rustc-link-lib=dylib=dl");
    println!("cargo:rustc-link-lib=dylib=stdc++");
}
