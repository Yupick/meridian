//! Cargador mínimo de guests freestanding (T6.1).
//!
//! Los guests son ELF64 `ET_EXEC` sin PIE, enlazados en [`GUEST_BASE`]. El
//! cargador valida el ELF, crea un espacio de direcciones propio (copiando el
//! mapeo del kernel para `0..4 GiB`), asigna páginas con el buddy allocator y
//! aplica W^X: texto RX, rodata R+NX, datos/bss RW+NX.
//!
//! El guest corre en ring 0 sobre una pila propia. No hay syscalls: recibe
//! [`GuestInfo`] con punteros a `putc`/`puts`, que el kernel implementa sobre
//! COM1. Esto permite compilar y ejecutar C/C++/Rust/Java freestanding sin
//! añadir todavía un scheduler o un ABI de usuario completo.

pub mod selftest;

use core::fmt;

use meridian_bootinfo::PAGE_SIZE;

use crate::console::Serial;
use crate::mm::buddy;
use crate::mm::paging::{self, PageFlags, PagingError};

/// Base virtual de los guests (128 MiB). Coincide con `userland/guest.ld`.
pub const GUEST_BASE: u64 = 0x0800_0000;
/// Límite del segmento de imagen; por encima empieza la pila del guest.
pub const GUEST_IMAGE_END: u64 = 0x0900_0000;
/// Pila de guest: 16 páginas (64 KiB).
pub const GUEST_STACK_BASE: u64 = 0x0900_0000;
pub const GUEST_STACK_PAGES: usize = 16;
/// Heap inicial para futuros guests con allocador: 16 páginas (64 KiB).
pub const GUEST_HEAP_BASE: u64 = 0x0a00_0000;
pub const GUEST_HEAP_PAGES: usize = 16;

const MAX_SEGMENTS: usize = 16;
const MAX_TRACKED_PAGES: usize = 160;
const PT_LOAD: u32 = 1;
const PF_X: u32 = 1;
const PF_W: u32 = 2;
const EM_X86_64: u16 = 62;
const ET_EXEC: u16 = 2;

/// ABI v0 entregada al guest en `rdi`.
#[repr(C)]
pub struct GuestInfo {
    pub version: u32,
    pub reserved: u32,
    pub putc: extern "C" fn(u8),
    pub puts: extern "C" fn(*const u8),
    pub heap_base: *mut u8,
    pub heap_len: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GuestError {
    TooShort,
    BadMagic,
    NotElf64Le,
    NotExecutable,
    NotX86_64,
    BadHeader,
    TooManySegments,
    BadSegment,
    OutsideGuestRange,
    NoMemory,
    Paging(PagingError),
    UnsafeMapping,
}

impl fmt::Display for GuestError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TooShort => write!(f, "ELF demasiado corto"),
            Self::BadMagic => write!(f, "magic ELF inválido"),
            Self::NotElf64Le => write!(f, "se esperaba ELF64 little-endian"),
            Self::NotExecutable => write!(f, "se esperaba ET_EXEC"),
            Self::NotX86_64 => write!(f, "se esperaba x86-64"),
            Self::BadHeader => write!(f, "cabecera ELF inválida"),
            Self::TooManySegments => write!(f, "demasiados segmentos PT_LOAD"),
            Self::BadSegment => write!(f, "segmento PT_LOAD inválido"),
            Self::OutsideGuestRange => write!(f, "segmento fuera del rango de guest"),
            Self::NoMemory => write!(f, "sin páginas libres para el guest"),
            Self::Paging(error) => write!(f, "paginación: {error}"),
            Self::UnsafeMapping => write!(f, "mapeo W^X inseguro en guest"),
        }
    }
}

impl From<PagingError> for GuestError {
    fn from(value: PagingError) -> Self {
        Self::Paging(value)
    }
}

#[derive(Clone, Copy, Debug, Default)]
struct Segment {
    file_offset: u64,
    vaddr: u64,
    file_size: u64,
    mem_size: u64,
    flags: u32,
}

#[derive(Clone, Copy, Debug)]
struct ParsedElf {
    entry: u64,
    segments: [Segment; MAX_SEGMENTS],
    count: usize,
}

#[derive(Clone, Copy, Debug)]
struct ImagePage {
    vaddr: u64,
    paddr: u64,
    writable: bool,
    executable: bool,
}

#[derive(Clone, Copy, Debug)]
struct MappedPage {
    paddr: u64,
}

struct PageSet {
    image: [ImagePage; MAX_TRACKED_PAGES],
    image_len: usize,
    other: [MappedPage; MAX_TRACKED_PAGES],
    other_len: usize,
}

impl PageSet {
    fn new() -> Self {
        Self {
            image: [ImagePage {
                vaddr: 0,
                paddr: 0,
                writable: false,
                executable: false,
            }; MAX_TRACKED_PAGES],
            image_len: 0,
            other: [MappedPage { paddr: 0 }; MAX_TRACKED_PAGES],
            other_len: 0,
        }
    }

    fn image_page(&mut self, vaddr: u64) -> Option<&mut ImagePage> {
        self.image[..self.image_len]
            .iter_mut()
            .find(|page| page.vaddr == vaddr)
    }

    fn push_image(&mut self, page: ImagePage) -> Result<(), GuestError> {
        if self.image_len >= MAX_TRACKED_PAGES {
            return Err(GuestError::NoMemory);
        }
        self.image[self.image_len] = page;
        self.image_len += 1;
        Ok(())
    }

    fn push_other(&mut self, page: MappedPage) -> Result<(), GuestError> {
        if self.other_len >= MAX_TRACKED_PAGES {
            return Err(GuestError::NoMemory);
        }
        self.other[self.other_len] = page;
        self.other_len += 1;
        Ok(())
    }

    fn free_all(&mut self) {
        for page in &self.image[..self.image_len] {
            let _ = buddy::free(page.paddr, 0);
        }
        for page in &self.other[..self.other_len] {
            let _ = buddy::free(page.paddr, 0);
        }
        self.image_len = 0;
        self.other_len = 0;
    }
}

/// Resultado de una ejecución de guest.
#[derive(Clone, Copy, Debug)]
pub struct Report {
    pub entry: u64,
    pub pages: usize,
    pub writable_executable_pages: u64,
    pub return_value: u64,
}

fn read_u16(data: &[u8], offset: usize) -> Option<u16> {
    let bytes = data.get(offset..offset + 2)?;
    Some(u16::from_le_bytes([bytes[0], bytes[1]]))
}

fn read_u32(data: &[u8], offset: usize) -> Option<u32> {
    let bytes = data.get(offset..offset + 4)?;
    Some(u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]))
}

fn read_u64(data: &[u8], offset: usize) -> Option<u64> {
    let bytes = data.get(offset..offset + 8)?;
    Some(u64::from_le_bytes([
        bytes[0], bytes[1], bytes[2], bytes[3], bytes[4], bytes[5], bytes[6], bytes[7],
    ]))
}

fn parse_elf(data: &[u8]) -> Result<ParsedElf, GuestError> {
    if data.len() < 64 {
        return Err(GuestError::TooShort);
    }
    if &data[0..4] != b"\x7fELF" {
        return Err(GuestError::BadMagic);
    }
    if data[4] != 2 || data[5] != 1 || data[6] != 1 {
        return Err(GuestError::NotElf64Le);
    }
    if read_u16(data, 16).ok_or(GuestError::BadHeader)? != ET_EXEC {
        return Err(GuestError::NotExecutable);
    }
    if read_u16(data, 18).ok_or(GuestError::BadHeader)? != EM_X86_64 {
        return Err(GuestError::NotX86_64);
    }

    let entry = read_u64(data, 24).ok_or(GuestError::BadHeader)?;
    let phoff = read_u64(data, 32).ok_or(GuestError::BadHeader)?;
    let phentsize = read_u16(data, 54).ok_or(GuestError::BadHeader)? as usize;
    let phnum = read_u16(data, 56).ok_or(GuestError::BadHeader)? as usize;
    if phentsize < 56 || phnum == 0 {
        return Err(GuestError::BadHeader);
    }

    let mut parsed = ParsedElf {
        entry,
        segments: [Segment::default(); MAX_SEGMENTS],
        count: 0,
    };
    let table_end = phoff
        .checked_add((phentsize as u64).saturating_mul(phnum as u64))
        .ok_or(GuestError::BadHeader)?;
    if table_end > data.len() as u64 {
        return Err(GuestError::BadHeader);
    }

    for index in 0..phnum {
        let base = phoff as usize + index * phentsize;
        let p_type = read_u32(data, base).ok_or(GuestError::BadHeader)?;
        if p_type != PT_LOAD {
            continue;
        }
        if parsed.count >= MAX_SEGMENTS {
            return Err(GuestError::TooManySegments);
        }
        let file_offset = read_u64(data, base + 8).ok_or(GuestError::BadHeader)?;
        let vaddr = read_u64(data, base + 16).ok_or(GuestError::BadHeader)?;
        let file_size = read_u64(data, base + 32).ok_or(GuestError::BadHeader)?;
        let mem_size = read_u64(data, base + 40).ok_or(GuestError::BadHeader)?;
        let flags = read_u32(data, base + 4).ok_or(GuestError::BadHeader)?;

        if file_size > mem_size || file_offset.checked_add(file_size).is_none() {
            return Err(GuestError::BadSegment);
        }
        if file_offset + file_size > data.len() as u64 {
            return Err(GuestError::BadSegment);
        }
        let end = vaddr
            .checked_add(mem_size)
            .ok_or(GuestError::OutsideGuestRange)?;
        if vaddr < GUEST_BASE || end > GUEST_IMAGE_END {
            return Err(GuestError::OutsideGuestRange);
        }
        if mem_size == 0 {
            continue;
        }
        parsed.segments[parsed.count] = Segment {
            file_offset,
            vaddr,
            file_size,
            mem_size,
            flags,
        };
        parsed.count += 1;
    }

    if parsed.count == 0 || entry < GUEST_BASE || entry >= GUEST_IMAGE_END {
        return Err(GuestError::BadHeader);
    }
    Ok(parsed)
}

fn alloc_and_map(root: u64, vaddr: u64, flags: PageFlags, set: &mut PageSet) -> Result<(), GuestError> {
    let paddr = buddy::alloc(0).ok_or(GuestError::NoMemory)?;
    if let Err(error) = paging::map_page_in(root, vaddr, paddr, flags) {
        let _ = buddy::free(paddr, 0);
        return Err(error.into());
    }
    set.push_other(MappedPage { paddr })?;
    Ok(())
}

fn alloc_image_page(
    root: u64,
    vaddr: u64,
    writable: bool,
    executable: bool,
    set: &mut PageSet,
) -> Result<(), GuestError> {
    let paddr = buddy::alloc(0).ok_or(GuestError::NoMemory)?;
    let initial = PageFlags {
        writable: true,
        executable: false,
        user: false,
    };
    if let Err(error) = paging::map_page_in(root, vaddr, paddr, initial) {
        let _ = buddy::free(paddr, 0);
        return Err(error.into());
    }
    set.push_image(ImagePage {
        vaddr,
        paddr,
        writable,
        executable,
    })?;
    Ok(())
}

fn copy_segments(
    root: u64,
    data: &[u8],
    parsed: &ParsedElf,
    set: &mut PageSet,
) -> Result<(), GuestError> {
    for segment in &parsed.segments[..parsed.count] {
        let final_writable = segment.flags & PF_W != 0;
        let final_executable = segment.flags & PF_X != 0;
        let start = segment.vaddr & !(PAGE_SIZE - 1);
        let end = (segment.vaddr + segment.mem_size + PAGE_SIZE - 1) & !(PAGE_SIZE - 1);
        let mut page = start;
        while page < end {
            if let Some(existing) = set.image_page(page) {
                existing.writable |= final_writable;
                existing.executable |= final_executable;
            } else {
                alloc_image_page(root, page, final_writable, final_executable, set)?;
            }
            page += PAGE_SIZE;
        }

        let copy_begin = segment.vaddr;
        let copy_end = segment.vaddr + segment.file_size;
        let zero_end = segment.vaddr + segment.mem_size;
        let mut address = copy_begin;
        while address < copy_end {
            let page = address & !(PAGE_SIZE - 1);
            let offset = (address - page) as usize;
            let remaining_in_page = (PAGE_SIZE - offset as u64).min(copy_end - address);
            let source = (segment.file_offset + (address - copy_begin)) as usize;
            // Se escribe por la ventana identidad del kernel, no por la VA del
            // guest: `root` aún no está activo durante la carga.
            let paddr = set.image_page(page).ok_or(GuestError::BadSegment)?.paddr;
            let dest = (paddr + offset as u64) as *mut u8;
            // SAFETY: paddr apunta a una página del buddy mapeada RW por la
            // ventana identidad del kernel; el rango fue validado contra el ELF.
            unsafe {
                core::ptr::copy_nonoverlapping(
                    data.as_ptr().add(source),
                    dest,
                    remaining_in_page as usize,
                );
            }
            address += remaining_in_page;
        }
        address = copy_end;
        while address < zero_end {
            let page = address & !(PAGE_SIZE - 1);
            let offset = (address - page) as usize;
            let remaining_in_page = (PAGE_SIZE - offset as u64).min(zero_end - address);
            let paddr = set.image_page(page).ok_or(GuestError::BadSegment)?.paddr;
            let dest = (paddr + offset as u64) as *mut u8;
            // SAFETY: paddr apunta a una página del buddy mapeada RW por la
            // ventana identidad del kernel; rango validado.
            unsafe {
                core::ptr::write_bytes(dest, 0, remaining_in_page as usize);
            }
            address += remaining_in_page;
        }
    }

    // Aplicar permisos finales. Texto: RX; rodata: R+NX; datos/bss: RW+NX.
    for page in &set.image[..set.image_len] {
        let flags = PageFlags {
            writable: page.writable,
            executable: page.executable,
            user: false,
        };
        paging::map_page_in(root, page.vaddr, page.paddr, flags)?;
    }
    Ok(())
}

fn map_range(root: u64, base: u64, pages: usize, set: &mut PageSet) -> Result<(), GuestError> {
    let flags = PageFlags {
        writable: true,
        executable: false,
        user: false,
    };
    for index in 0..pages {
        let vaddr = base + index as u64 * PAGE_SIZE;
        alloc_and_map(root, vaddr, flags, set)?;
    }
    Ok(())
}

extern "C" fn guest_putc(byte: u8) {
    Serial::new().write_byte(byte);
}

extern "C" fn guest_puts(text: *const u8) {
    if text.is_null() {
        return;
    }
    let mut serial = Serial::new();
    let mut offset = 0usize;
    while offset < 4096 {
        // SAFETY: el guest entrega un puntero a su rodata; se limita la lectura
        // y el ABI exige NUL final.
        let byte = unsafe { *text.add(offset) };
        if byte == 0 {
            break;
        }
        serial.write_byte(byte);
        offset += 1;
    }
}

core::arch::global_asm!(
    ".global meridian_call_guest",
    ".type meridian_call_guest,@function",
    "meridian_call_guest:",
    "push r12",
    "mov rax, rdi",
    "mov rdi, rdx",
    "mov r12, rsp",
    "mov rsp, rsi",
    "call rax",
    "mov rsp, r12",
    "pop r12",
    "ret",
    ".size meridian_call_guest, .-meridian_call_guest",
);

extern "C" {
    fn meridian_call_guest(entry: u64, stack_top: u64, info: *const GuestInfo) -> u64;
}

/// Carga y ejecuta un ELF de guest. Devuelve un informe o un error seguro.
pub fn run_elf(data: &[u8]) -> Result<Report, GuestError> {
    let parsed = parse_elf(data)?;
    let root = paging::create_address_space()?;
    let mut set = PageSet::new();

    let load_result = copy_segments(root, data, &parsed, &mut set);
    if let Err(error) = load_result {
        set.free_all();
        return Err(error);
    }
    if let Err(error) = map_range(root, GUEST_STACK_BASE, GUEST_STACK_PAGES, &mut set) {
        set.free_all();
        return Err(error);
    }
    if let Err(error) = map_range(root, GUEST_HEAP_BASE, GUEST_HEAP_PAGES, &mut set) {
        set.free_all();
        return Err(error);
    }

    let audit = match paging::audit_root(root) {
        Ok(audit) => audit,
        Err(error) => {
            set.free_all();
            return Err(error.into());
        }
    };
    if audit.writable_executable_pages != 0 || !audit.nxe_enabled {
        set.free_all();
        return Err(GuestError::UnsafeMapping);
    }

    let info = GuestInfo {
        version: 1,
        reserved: 0,
        putc: guest_putc,
        puts: guest_puts,
        heap_base: GUEST_HEAP_BASE as *mut u8,
        heap_len: GUEST_HEAP_PAGES * PAGE_SIZE as usize,
    };
    let kernel_root = paging::kernel_root();
    let pages = set.image_len + set.other_len;
    paging::switch(root);
    // SAFETY: el guest fue validado y sus páginas tienen permisos W^X; la pila
    // apunta al final del rango mapeado RW.
    let return_value = unsafe {
        meridian_call_guest(
            parsed.entry,
            GUEST_STACK_BASE + GUEST_STACK_PAGES as u64 * PAGE_SIZE,
            &info,
        )
    };
    paging::switch(kernel_root);
    set.free_all();

    Ok(Report {
        entry: parsed.entry,
        pages,
        writable_executable_pages: audit.writable_executable_pages,
        return_value,
    })
}
