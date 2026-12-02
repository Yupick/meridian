//! Auto-pruebas T6.3: JVM mínima y ejecución de un class file Java.

use core::fmt::Write;

use crate::console::{Console, WARN};

const JAVA_HELLO: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/java/JavaHello.class"));

pub fn run(console: &mut Console) -> bool {
    let _ = writeln!(
        console,
        "T6.3: Java class ready ({} bytes)",
        JAVA_HELLO.len()
    );

    match super::execute(JAVA_HELLO, console) {
        Ok(report) => {
            let _ = writeln!(
                console,
                "T6.3: Java class parsed PASS (cp={}, methods={})",
                report.constants, report.methods
            );
            let _ = writeln!(
                console,
                "T6.3: Java bytecode executed PASS (instructions={}, output={} bytes)",
                report.instructions, report.output_bytes
            );
        }
        Err(error) => {
            console.set_foreground(WARN);
            let _ = writeln!(console, "T6.3: Java VM FAIL: {error}");
            return false;
        }
    }

    if super::execute(b"not a Java class", console).is_err() {
        let _ = writeln!(console, "T6.3: invalid class rejected PASS");
    } else {
        console.set_foreground(WARN);
        let _ = writeln!(console, "T6.3: invalid class rejected FAIL");
        return false;
    }

    let _ = writeln!(console, "T6.3: Java VM tests PASS");
    true
}
