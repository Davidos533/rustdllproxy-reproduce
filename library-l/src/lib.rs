use winapi::um::libloaderapi::{GetProcAddress, LoadLibraryA};
use std::ffi::CString;
use dllproxymacros::{prehook, posthook, fullhook};
#[prehook("library_.dll", "add")]
fn add(mut left: u64, mut right: u64) -> u64 {
    println!("Pre hook!");
    left = 0;
    right = 0;
}
