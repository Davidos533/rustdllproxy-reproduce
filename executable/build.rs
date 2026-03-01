use std::{env, fs, path::PathBuf};

fn main() {
    let manifest_dir = env::var("CARGO_MANIFEST_DIR").unwrap();

    let profile = env::var("PROFILE").unwrap_or_else(|_| "release".to_string());
    let target = env::var("TARGET").unwrap_or_else(|_| "x86_64-pc-windows-msvc".to_string());

    let lib_path = PathBuf::from(manifest_dir)
        .parent()
        .unwrap()
        .join("target")
        .join(target)
        .join(profile);

    let old_name = lib_path.join("library.dll.lib");
    let new_name = lib_path.join("library.lib");

    match fs::rename(&old_name, &new_name) {
        Ok(_) => println!("Renamed: {:?}", new_name),
        Err(e) => eprintln!("Failed rename: {}", e),
    }

    let old_name = lib_path.join("library_l.dll");
    let new_name = lib_path.join("library.dll");

    match fs::rename(&old_name, &new_name) {
        Ok(_) => println!("Renamed: {:?}", new_name),
        Err(e) => eprintln!("Failed rename: {}", e),
    }

    println!("cargo:rustc-link-search=native={}", lib_path.display());

    println!("cargo:rustc-link-lib=dylib=library");
}
