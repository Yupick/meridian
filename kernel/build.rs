//! Pasa el linker script específico del kernel a `rust-lld` y compila los
//! guests freestanding que el cargador T6 embebe con `include_bytes!`.

use std::env;
use std::path::PathBuf;
use std::process::Command;

fn main() {
    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR"));
    let root = manifest_dir
        .parent()
        .expect("kernel debe estar dentro del workspace")
        .to_path_buf();
    let linker_script = manifest_dir.join("linker.ld");

    println!("cargo:rustc-link-arg=-T{}", linker_script.display());
    // El target x86_64-unknown-none puede producir un static-pie según la
    // versión de Rust. El bootloader carga una imagen ET_EXEC en una dirección
    // física fija, así que forzamos un ejecutable no-PIE.
    println!("cargo:rustc-link-arg=--no-pie");
    println!("cargo:rustc-link-arg=--gc-sections");
    println!("cargo:rerun-if-changed={}", linker_script.display());
    println!("cargo:rerun-if-changed=build.rs");

    let out_dir = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR"));
    let guest_dir = out_dir.join("guests");
    let script = root.join("tools/build-guests.py");
    let status = Command::new("python3")
        .arg(&script)
        .arg(&guest_dir)
        .current_dir(&root)
        .status()
        .expect("no se pudo ejecutar tools/build-guests.py");
    if !status.success() {
        panic!("tools/build-guests.py falló con estado {status}");
    }

    let java_dir = out_dir.join("java");
    let java_script = root.join("tools/build-java-guest.py");
    let status = Command::new("python3")
        .arg(&java_script)
        .arg(java_dir.join("JavaHello.class"))
        .current_dir(&root)
        .status()
        .expect("no se pudo ejecutar tools/build-java-guest.py");
    if !status.success() {
        panic!("tools/build-java-guest.py falló con estado {status}");
    }

    for path in [
        "tools/build-guests.py",
        "tools/build-java-guest.py",
        "userland/guests/JavaHello.java",
        "userland/guest.ld",
        "userland/libmeridian/include/meridian.h",
        "userland/libmeridian/runtime.c",
        "userland/guests/c_hello.c",
        "userland/guests/cpp_hello.cpp",
        "userland/guests/rust_hello.rs",
    ] {
        println!("cargo:rerun-if-changed={}", root.join(path).display());
    }
}
