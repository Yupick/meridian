# Runtime de Java (T6.3)

T6.3 incorpora una JVM mínima escrita desde la especificación pública de class
files (JVMS). Interpreta un subconjunto suficiente para ejecutar un `main` Java
que imprime por `System.out`, sin depender de `javac`, `java` ni una librería
estándar de Java en tiempo de ejecución.

## Alcance

- Parser de class file: magic, constant pool, `this_class`/`super_class`,
  interfaces, campos, métodos y atributo `Code`.
- Búsqueda de `public static void main(String[])`.
- Intérprete de bytecode con pila de operandos fija:
  - `nop`, `ldc`, `ldc_w`.
  - `getstatic` para `java/lang/System.out:Ljava/io/PrintStream;`.
  - `invokevirtual` para `PrintStream.print/println(String)`.
  - `return`.
- Salida por la consola del kernel (COM1 + framebuffer).
- Sin `alloc`: constant pool y pila de operandos usan arrays fijos.
- `tools/build-java-guest.py` genera directamente un `.class` válido sin
  `javac`; el fuente de referencia está en
  `userland/guests/JavaHello.java`.

No es una JVM completa: no hay recolector de basura, hilos, class loader,
verificación completa, excepciones, JNI ni librería estándar. El objetivo es
demostrar un programa Java verificable dentro de Meridian.

## Programa de ejemplo

```java
public class JavaHello {
    public static void main(String[] args) {
        System.out.println("MERIDIAN JAVA OK");
        System.out.println("T6.3: Java guest executed");
    }
}
```

El generador produce un class file Java 8 (major 52) con el método `main` y las
referencias `System.out`/`PrintStream.println`. El `java` del host puede usarse
para validar el mismo artefacto; la QA lo hace de forma opcional.

## Estructura

```
userland/guests/JavaHello.java     fuente Java de referencia
tools/build-java-guest.py          generador de class file sin javac
kernel/java/mod.rs                 parser, JVM mínima y errores
kernel/java/selftest.rs            marcadores y validación en QEMU
tests/run-java-guest.sh            QA de integración
```

## Flujo de build

`kernel/build.rs` invoca `tools/build-java-guest.py` y escribe
`$OUT_DIR/java/JavaHello.class`. El kernel lo embebe con `include_bytes!` y lo
ejecuta en el selftest de T6.3.

```bash
python3 tools/build-java-guest.py build/java/JavaHello.class
java -cp build/java JavaHello   # validación opcional con JRE del host
tools/build.sh
tests/run-java-guest.sh
```

## QA

`tests/run-java-guest.sh` exige:

- `T6.1: C/C++ guest tests PASS` y `T6.2: Rust guest tests PASS` (sin
  regresión de guests).
- `T6.3: Java class ready`.
- `T6.3: Java class parsed PASS (cp=... methods=1)`.
- `MERIDIAN JAVA OK`.
- `T6.3: Java guest executed`.
- `T6.3: Java bytecode executed PASS`.
- `T6.3: invalid class rejected PASS`.
- `T6.3: Java VM tests PASS`.

También falla si el kernel hace panic o si aparece un marcador
`T6.1/T6.2/T6.3: ... FAIL`.

## Limitaciones actuales

- Subconjunto de bytecode limitado al programa de ejemplo y a
  `System.out.print/println(String)`.
- El class file se genera con Python porque el entorno no tiene `javac`; no se
  compila Java arbitrario.
- La JVM corre en el kernel, no en un proceso de usuario aislado.
