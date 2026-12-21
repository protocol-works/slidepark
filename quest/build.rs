//! Linker settings for the Android library.

fn main() {
    println!("cargo::rerun-if-changed=build.rs");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("android") {
        // Rune defines an empty `android_main` of its own, to satisfy the linker in apps that it
        // hosts. The first definition wins, and this crate's objects come before its libraries'.
        println!("cargo::rustc-cdylib-link-arg=-Wl,--allow-multiple-definition");
    }
}
