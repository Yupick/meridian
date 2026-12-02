//! Perfil de plataforma x86-64 (T7.2).
//!
//! Meridian usa un perfil de referencia basado en UEFI x86-64, GOP y las
//! extensiones mínimas que el kernel ya necesita. La comprobación se ejecuta
//! antes de inicializar la memoria y sirve para fallar pronto en plataformas
//! incompatibles, además de dejar evidencia verificable por QA.

use core::fmt::Write;

use meridian_bootinfo::BootInfo;

use crate::console::{Console, OK, TEXT, WARN};
use crate::memory::MemorySummary;

/// Bits de CPUID.1:EDX que el perfil considera obligatorios.
const REQUIRED_EDX: u32 =
    (1 << 3) | (1 << 4) | (1 << 6) | (1 << 8) | (1 << 9) | (1 << 15) | (1 << 25) | (1 << 26);
// PSE, TSC, PAE, CX8, APIC, CMOV, SSE, SSE2.

/// Bits de CPUID.80000001h:EDX obligatorios (NX y long mode).
const REQUIRED_EXT_EDX: u32 = (1 << 20) | (1 << 29);

struct CpuProfile {
    vendor: [u8; 12],
    family: u32,
    model: u32,
    stepping: u32,
    edx: u32,
    ext_edx: u32,
}

impl CpuProfile {
    fn detect() -> Option<Self> {
        // CPUID es una instrucción de descubrimiento sin efectos laterales.
        let leaf0 = core::arch::x86_64::__cpuid(0);
        if leaf0.eax < 1 {
            return None;
        }
        let leaf1 = core::arch::x86_64::__cpuid(1);

        let ext0 = core::arch::x86_64::__cpuid(0x8000_0000);
        let ext1 = if ext0.eax >= 0x8000_0001 {
            // La hoja extendida existe según CPUID.80000000h:EAX.
            core::arch::x86_64::__cpuid(0x8000_0001)
        } else {
            core::arch::x86_64::CpuidResult {
                eax: 0,
                ebx: 0,
                ecx: 0,
                edx: 0,
            }
        };

        let mut vendor = [0u8; 12];
        vendor[0..4].copy_from_slice(&leaf0.ebx.to_le_bytes());
        vendor[4..8].copy_from_slice(&leaf0.edx.to_le_bytes());
        vendor[8..12].copy_from_slice(&leaf0.ecx.to_le_bytes());

        let base_family = (leaf1.eax >> 8) & 0xf;
        let base_model = (leaf1.eax >> 4) & 0xf;
        let ext_family = (leaf1.eax >> 20) & 0xff;
        let ext_model = (leaf1.eax >> 16) & 0xf;
        let family = if base_family == 0xf {
            base_family + ext_family
        } else {
            base_family
        };
        let model = if base_family == 0x6 || base_family == 0xf {
            (ext_model << 4) | base_model
        } else {
            base_model
        };

        Some(Self {
            vendor,
            family,
            model,
            stepping: leaf1.eax & 0xf,
            edx: leaf1.edx,
            ext_edx: ext1.edx,
        })
    }

    fn vendor_str(&self) -> &str {
        core::str::from_utf8(&self.vendor).unwrap_or("unknown")
    }

    fn has_edx(&self, bit: u32) -> bool {
        self.edx & (1 << bit) != 0
    }

    fn has_ext_edx(&self, bit: u32) -> bool {
        self.ext_edx & (1 << bit) != 0
    }

    fn reference_compatible(&self) -> bool {
        self.edx & REQUIRED_EDX == REQUIRED_EDX && self.ext_edx & REQUIRED_EXT_EDX == REQUIRED_EXT_EDX
    }
}

/// Comprueba el perfil de plataforma y deja marcadores T7.2 por COM1/GOP.
///
/// Devuelve `false` si falta alguna extensión obligatoria; el llamador debe
/// detener el arranque con un mensaje explícito.
pub fn init(console: &mut Console, info: &BootInfo) -> bool {
    let Some(cpu) = CpuProfile::detect() else {
        console.set_foreground(WARN);
        let _ = writeln!(console, "T7.2: reference board profile FAIL (CPUID no disponible)");
        console.set_foreground(TEXT);
        return false;
    };

    console.set_foreground(TEXT);
    let _ = writeln!(
        console,
        "T7.2: CPU vendor={} family={} model={} stepping={}",
        cpu.vendor_str(),
        cpu.family,
        cpu.model,
        cpu.stepping
    );
    let _ = writeln!(
        console,
        "T7.2: CPU features SSE2={} APIC={} TSC={} NX={} LM={}",
        cpu.has_edx(26) as u8,
        cpu.has_edx(9) as u8,
        cpu.has_edx(4) as u8,
        cpu.has_ext_edx(20) as u8,
        cpu.has_ext_edx(29) as u8
    );

    let memory = MemorySummary::from_map(&info.memory_map);
    let _ = writeln!(
        console,
        "T7.2: platform x86_64 UEFI GOP={}x{} usable={} MiB",
        info.framebuffer.width,
        info.framebuffer.height,
        memory.usable_mib()
    );

    if !cpu.reference_compatible() {
        let missing_edx = REQUIRED_EDX & !cpu.edx;
        let missing_ext = REQUIRED_EXT_EDX & !cpu.ext_edx;
        console.set_foreground(WARN);
        let _ = writeln!(
            console,
            "T7.2: reference board profile FAIL (missing edx=0x{missing_edx:08X} ext=0x{missing_ext:08X})"
        );
        console.set_foreground(TEXT);
        return false;
    }

    console.set_foreground(OK);
    let _ = writeln!(console, "T7.2: reference board profile PASS");
    console.set_foreground(TEXT);
    true
}
