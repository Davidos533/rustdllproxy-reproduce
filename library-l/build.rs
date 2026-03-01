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
        .join(profile)
        .join("library.dll");

    match fs::remove_file(&lib_path) {
        Ok(_) => println!("Dleted: {:?}", lib_path),
        Err(e) => eprintln!("Delete failed {:?}: {}", lib_path, e),
    }
}
