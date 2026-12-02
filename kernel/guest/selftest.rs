//! Auto-pruebas T6.1: carga y ejecución de guests C/C++.

use core::fmt::Write;

use crate::console::{Console, WARN};

const C_HELLO: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/guests/c_hello.elf"));
const CPP_HELLO: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/guests/cpp_hello.elf"));
const RUST_HELLO: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/guests/rust_hello.elf"));

pub fn run(console: &mut Console) -> bool {
    let _ = writeln!(console, "T6.1: guest ABI v1 ready (base=0x08000000)");

    match super::run_elf(C_HELLO) {
        Ok(report) => {
            if report.entry != super::GUEST_BASE || report.writable_executable_pages != 0 {
                console.set_foreground(WARN);
                let _ = writeln!(
                    console,
                    "T6.1: C guest FAIL: entry=0x{:016X}, WX={}",
                    report.entry, report.writable_executable_pages
                );
                return false;
            }
            let _ = writeln!(
                console,
                "T6.1: C guest loaded PASS (entry=0x{:016X}, pages={}, ret={})",
                report.entry, report.pages, report.return_value
            );
        }
        Err(error) => {
            console.set_foreground(WARN);
            let _ = writeln!(console, "T6.1: C guest FAIL: {error}");
            return false;
        }
    }

    match super::run_elf(CPP_HELLO) {
        Ok(report) => {
            if report.entry != super::GUEST_BASE || report.writable_executable_pages != 0 {
                console.set_foreground(WARN);
                let _ = writeln!(
                    console,
                    "T6.1: C++ guest FAIL: entry=0x{:016X}, WX={}",
                    report.entry, report.writable_executable_pages
                );
                return false;
            }
            let _ = writeln!(
                console,
                "T6.1: C++ guest loaded PASS (entry=0x{:016X}, pages={}, ret={})",
                report.entry, report.pages, report.return_value
            );
        }
        Err(error) => {
            console.set_foreground(WARN);
            let _ = writeln!(console, "T6.1: C++ guest FAIL: {error}");
            return false;
        }
    }

    if super::run_elf(b"not an ELF").is_err() {
        let _ = writeln!(console, "T6.1: invalid guest rejected PASS");
    } else {
        console.set_foreground(WARN);
        let _ = writeln!(console, "T6.1: invalid guest rejected FAIL");
        return false;
    }

    let _ = writeln!(console, "T6.1: guest W^X audit PASS");
    let _ = writeln!(console, "T6.1: C/C++ guest tests PASS");

    let _ = writeln!(console, "T6.2: Rust guest ABI v1 ready (base=0x08000000)");
    match super::run_elf(RUST_HELLO) {
        Ok(report) => {
            if report.entry != super::GUEST_BASE || report.writable_executable_pages != 0 {
                console.set_foreground(WARN);
                let _ = writeln!(
                    console,
                    "T6.2: Rust guest FAIL: entry=0x{:016X}, WX={}",
                    report.entry, report.writable_executable_pages
                );
                return false;
            }
            let _ = writeln!(
                console,
                "T6.2: Rust guest loaded PASS (entry=0x{:016X}, pages={}, ret={})",
                report.entry, report.pages, report.return_value
            );
        }
        Err(error) => {
            console.set_foreground(WARN);
            let _ = writeln!(console, "T6.2: Rust guest FAIL: {error}");
            return false;
        }
    }

    let _ = writeln!(console, "T6.2: Rust guest W^X audit PASS");
    let _ = writeln!(console, "T6.2: Rust guest tests PASS");
    true
}
