#!/usr/bin/env python3
"""Compila guests freestanding de Meridian para el cargador T6.

Uso interno: `python3 tools/build-guests.py <directorio-salida>`.
El kernel/build.rs llama a este script y embebe los ELF con include_bytes!.

No usa libc, libstdc++ ni el runtime de Java del host. C/C++ se compilan con
gcc/g++ porque el entorno de desarrollo puede no tener clang. Rust se compila
con el `rustc` del host para `x86_64-unknown-none`, sin libstd. Los binarios son
ELF64 x86-64 ET_EXEC compatibles con el cargador del kernel.
"""

from __future__ import annotations

import os
import shutil
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
USERLAND = ROOT / "userland"
INCLUDE = USERLAND / "libmeridian" / "include"
RUNTIME = USERLAND / "libmeridian" / "runtime.c"
GUESTS = USERLAND / "guests"
LINKER = USERLAND / "guest.ld"

CFLAGS = [
    "-O2",
    "-ffreestanding",
    "-fno-builtin",
    "-fno-pie",
    "-fno-stack-protector",
    "-fno-asynchronous-unwind-tables",
    "-fno-unwind-tables",
    "-mno-red-zone",
    "-ffunction-sections",
    "-fdata-sections",
    "-Wall",
    "-Wextra",
    "-Werror",
    f"-I{INCLUDE}",
]

CFLAGS_C = CFLAGS + ["-std=gnu11"]

CXXFLAGS = CFLAGS + [
    "-std=gnu++17",
    "-fno-exceptions",
    "-fno-rtti",
    "-fno-threadsafe-statics",
    "-fno-use-cxa-atexit",
]

RUSTFLAGS = [
    "--edition",
    "2021",
    "-O",
    "--target",
    "x86_64-unknown-none",
    "-C",
    "panic=abort",
    "-C",
    "relocation-model=static",
    "-C",
    "link-arg=--no-pie",
    "-C",
    "link-arg=--gc-sections",
]

LDFLAGS = [
    "-nostdlib",
    "-nostartfiles",
    "-no-pie",
    "-Wl,-T," + str(LINKER),
    "-Wl,--build-id=none",
    "-Wl,--gc-sections",
    "-Wl,-z,max-page-size=4096",
    "-Wl,-z,noexecstack",
]


def run(cmd: list[str]) -> None:
    print("[guests] " + " ".join(cmd), flush=True)
    subprocess.run(cmd, cwd=ROOT, check=True)


def require(tool: str) -> str:
    path = shutil.which(tool)
    if path is None:
        raise SystemExit(f"[guests] ERROR: falta la herramienta '{tool}'")
    return path


def compile_c(out: Path, source: Path, output: Path) -> None:
    cc = require("gcc")
    run([cc, *CFLAGS_C, "-c", str(RUNTIME), "-o", str(out / "runtime-c.o")])
    run(
        [
            cc,
            *CFLAGS_C,
            str(source),
            str(out / "runtime-c.o"),
            *LDFLAGS,
            "-o",
            str(output),
        ]
    )


def compile_rust(out: Path, source: Path, output: Path) -> None:
    rustc = require("rustc")
    run(
        [
            rustc,
            *RUSTFLAGS,
            "-C",
            f"link-arg=-T{LINKER}",
            "-C",
            "link-arg=--build-id=none",
            "-o",
            str(output),
            str(source),
        ]
    )


def compile_cpp(out: Path, source: Path, output: Path) -> None:
    cxx = require("g++")
    cc = require("gcc")
    run([cc, *CFLAGS_C, "-c", str(RUNTIME), "-o", str(out / "runtime-cpp.o")])
    run(
        [
            cxx,
            *CXXFLAGS,
            str(source),
            str(out / "runtime-cpp.o"),
            *LDFLAGS,
            "-o",
            str(output),
        ]
    )


def main() -> int:
    if len(sys.argv) != 2:
        raise SystemExit("uso: tools/build-guests.py <directorio-salida>")
    out = Path(sys.argv[1]).resolve()
    out.mkdir(parents=True, exist_ok=True)

    compile_c(out, GUESTS / "c_hello.c", out / "c_hello.elf")
    compile_cpp(out, GUESTS / "cpp_hello.cpp", out / "cpp_hello.elf")
    compile_rust(out, GUESTS / "rust_hello.rs", out / "rust_hello.elf")

    print("[guests] C/C++/Rust guests OK", flush=True)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
