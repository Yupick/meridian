#!/usr/bin/env python3
"""Genera un .class Java válido sin depender de javac.

El entorno de desarrollo de Meridian no incluye javac. Este generador escribe
directamente un class file (JVMS) equivalente a:

    public class JavaHello {
        public static void main(String[] args) {
            System.out.println("MERIDIAN JAVA OK");
            System.out.println("T6.3: Java guest executed");
        }
    }

El class file se usa como entrada de la JVM mínima del kernel (T6.3) y puede
validarse opcionalmente con el `java` del host.
"""

from __future__ import annotations

import argparse
import struct
from pathlib import Path

ACC_PUBLIC = 0x0001
ACC_STATIC = 0x0008
ACC_SUPER = 0x0020

JAVA_MAJOR = 52  # Java 8, suficiente para esta JVM mínima.


class ConstantPool:
    def __init__(self) -> None:
        self.entries: list[bytes] = []

    def add(self, entry: bytes) -> int:
        self.entries.append(entry)
        return len(self.entries)

    def utf8(self, text: str) -> int:
        data = text.encode("utf-8")
        return self.add(b"\x01" + struct.pack(">H", len(data)) + data)

    def class_(self, name: str) -> int:
        return self.add(b"\x07" + struct.pack(">H", self.utf8(name)))

    def string(self, text: str) -> int:
        return self.add(b"\x08" + struct.pack(">H", self.utf8(text)))

    def name_and_type(self, name: str, descriptor: str) -> int:
        return self.add(
            b"\x0c"
            + struct.pack(">H", self.utf8(name))
            + struct.pack(">H", self.utf8(descriptor))
        )

    def fieldref(self, class_name: str, name: str, descriptor: str) -> int:
        return self.add(
            b"\x09"
            + struct.pack(">H", self.class_(class_name))
            + struct.pack(">H", self.name_and_type(name, descriptor))
        )

    def methodref(self, class_name: str, name: str, descriptor: str) -> int:
        return self.add(
            b"\x0a"
            + struct.pack(">H", self.class_(class_name))
            + struct.pack(">H", self.name_and_type(name, descriptor))
        )

    def encode(self) -> bytes:
        count = len(self.entries) + 1
        return struct.pack(">H", count) + b"".join(self.entries)


def code_attribute(cp: ConstantPool, code: bytes, max_stack: int, max_locals: int) -> bytes:
    name = cp.utf8("Code")
    body = (
        struct.pack(">H", max_stack)
        + struct.pack(">H", max_locals)
        + struct.pack(">I", len(code))
        + code
        + struct.pack(">H", 0)  # exception_table_length
        + struct.pack(">H", 0)  # attributes_count
    )
    return struct.pack(">H", name) + struct.pack(">I", len(body)) + body


def build_class() -> bytes:
    cp = ConstantPool()

    this_class = cp.class_("JavaHello")
    super_class = cp.class_("java/lang/Object")

    main_name = cp.utf8("main")
    main_desc = cp.utf8("([Ljava/lang/String;)V")

    out_field = cp.fieldref(
        "java/lang/System", "out", "Ljava/io/PrintStream;"
    )
    println = cp.methodref(
        "java/io/PrintStream", "println", "(Ljava/lang/String;)V"
    )

    first = cp.string("MERIDIAN JAVA OK")
    second = cp.string("T6.3: Java guest executed")

    code = bytearray()
    code += bytes([0xB2]) + struct.pack(">H", out_field)      # getstatic System.out
    code += bytes([0x12, first])                              # ldc "MERIDIAN JAVA OK"
    code += bytes([0xB6]) + struct.pack(">H", println)         # invokevirtual println
    code += bytes([0xB2]) + struct.pack(">H", out_field)      # getstatic System.out
    code += bytes([0x12, second])                             # ldc "T6.3: ..."
    code += bytes([0xB6]) + struct.pack(">H", println)         # invokevirtual println
    code += bytes([0xB1])                                     # return

    code_attr = code_attribute(cp, bytes(code), max_stack=2, max_locals=1)

    method = (
        struct.pack(">H", ACC_PUBLIC | ACC_STATIC)
        + struct.pack(">H", main_name)
        + struct.pack(">H", main_desc)
        + struct.pack(">H", 1)
        + code_attr
    )

    header = (
        struct.pack(">I", 0xCAFEBABE)
        + struct.pack(">H", 0)
        + struct.pack(">H", JAVA_MAJOR)
        + cp.encode()
        + struct.pack(">H", ACC_PUBLIC | ACC_SUPER)
        + struct.pack(">H", this_class)
        + struct.pack(">H", super_class)
        + struct.pack(">H", 0)  # interfaces_count
        + struct.pack(">H", 0)  # fields_count
        + struct.pack(">H", 1)  # methods_count
        + method
        + struct.pack(">H", 0)  # class attributes_count
    )
    return header


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "output",
        nargs="?",
        default="build/java/JavaHello.class",
        help="ruta del .class a generar (default: build/java/JavaHello.class)",
    )
    args = parser.parse_args()

    output = Path(args.output)
    output.parent.mkdir(parents=True, exist_ok=True)
    data = build_class()
    output.write_bytes(data)
    print(f"[java] {output} ({len(data)} bytes)")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
