//! JVM mínima para T6.3.
//!
//! Interpreta un subconjunto del class file de la JVMS suficiente para ejecutar
//! un `main` que imprime por `System.out`. No usa `alloc`: la constant pool y
//! la pila de operandos viven en arrays fijos. El objetivo es demostrar un
//! runtime Java verificable dentro de Meridian, no implementar la JVM completa.

pub mod selftest;

use core::fmt;
use core::str;

use crate::console::Console;

/// Máximo de entradas de constant pool que acepta esta JVM mínima.
pub const MAX_CP: usize = 64;
const MAX_OPERAND_STACK: usize = 16;

const ACC_STATIC: u16 = 0x0008;

const OP_NOP: u8 = 0x00;
const OP_LDC: u8 = 0x12;
const OP_LDC_W: u8 = 0x13;
const OP_GETSTATIC: u8 = 0xB2;
const OP_INVOKEVIRTUAL: u8 = 0xB6;
const OP_RETURN: u8 = 0xB1;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum JavaError {
    Truncated,
    BadMagic,
    TooManyConstants,
    BadConstantPoolIndex,
    UnsupportedConstant(u8),
    ExpectedUtf8,
    ExpectedClass,
    ExpectedString,
    ExpectedNameAndType,
    ExpectedFieldref,
    ExpectedMethodref,
    BadAttribute,
    NoMain,
    MainWithoutCode,
    UnsupportedOpcode(u8),
    UnsupportedField,
    UnsupportedMethod,
    InvalidUtf8,
    StackUnderflow,
    StackOverflow,
    NoReturn,
}

impl fmt::Display for JavaError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Truncated => write!(f, "class file truncado"),
            Self::BadMagic => write!(f, "magic de class file inválido"),
            Self::TooManyConstants => write!(f, "constant pool demasiado grande"),
            Self::BadConstantPoolIndex => write!(f, "índice de constant pool inválido"),
            Self::UnsupportedConstant(tag) => write!(f, "constante JVM no soportada: tag {tag}"),
            Self::ExpectedUtf8 => write!(f, "se esperaba Utf8"),
            Self::ExpectedClass => write!(f, "se esperaba Class"),
            Self::ExpectedString => write!(f, "se esperaba String"),
            Self::ExpectedNameAndType => write!(f, "se esperaba NameAndType"),
            Self::ExpectedFieldref => write!(f, "se esperaba Fieldref"),
            Self::ExpectedMethodref => write!(f, "se esperaba Methodref"),
            Self::BadAttribute => write!(f, "atributo Code mal formado"),
            Self::NoMain => write!(f, "no se encontró main([Ljava/lang/String;)V"),
            Self::MainWithoutCode => write!(f, "main sin atributo Code"),
            Self::UnsupportedOpcode(op) => write!(f, "opcode JVM no soportado: 0x{op:02X}"),
            Self::UnsupportedField => write!(f, "campo JVM no soportado"),
            Self::UnsupportedMethod => write!(f, "método JVM no soportado"),
            Self::InvalidUtf8 => write!(f, "string Java no es UTF-8 válido"),
            Self::StackUnderflow => write!(f, "pila de operandos vacía"),
            Self::StackOverflow => write!(f, "pila de operandos llena"),
            Self::NoReturn => write!(f, "main terminó sin return"),
        }
    }
}

#[derive(Clone, Copy)]
enum Cp<'a> {
    Empty,
    Utf8(&'a [u8]),
    Class(u16),
    String(u16),
    NameAndType { name: u16, descriptor: u16 },
    Fieldref { class: u16, name_type: u16 },
    Methodref { class: u16, name_type: u16 },
}

#[derive(Clone, Copy)]
struct Method<'a> {
    code: &'a [u8],
    #[allow(dead_code)]
    max_stack: u16,
    #[allow(dead_code)]
    max_locals: u16,
}

struct Class<'a> {
    cp: [Cp<'a>; MAX_CP],
    cp_count: usize,
    method_count: usize,
    main: Method<'a>,
}

#[derive(Clone, Copy)]
enum Value<'a> {
    Str(&'a [u8]),
    PrintStream,
}

pub struct Report {
    pub constants: usize,
    pub methods: usize,
    pub instructions: usize,
    pub output_bytes: usize,
}

struct Reader<'a> {
    data: &'a [u8],
    pos: usize,
}

impl<'a> Reader<'a> {
    fn new(data: &'a [u8]) -> Self {
        Self { data, pos: 0 }
    }

    fn u1(&mut self) -> Result<u8, JavaError> {
        if self.pos >= self.data.len() {
            return Err(JavaError::Truncated);
        }
        let value = self.data[self.pos];
        self.pos += 1;
        Ok(value)
    }

    fn u2(&mut self) -> Result<u16, JavaError> {
        let bytes = self.take(2)?;
        Ok(u16::from_be_bytes([bytes[0], bytes[1]]))
    }

    fn u4(&mut self) -> Result<u32, JavaError> {
        let bytes = self.take(4)?;
        Ok(u32::from_be_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]))
    }

    fn take(&mut self, len: usize) -> Result<&'a [u8], JavaError> {
        let end = self.pos.checked_add(len).ok_or(JavaError::Truncated)?;
        if end > self.data.len() {
            return Err(JavaError::Truncated);
        }
        let slice = &self.data[self.pos..end];
        self.pos = end;
        Ok(slice)
    }

    fn skip(&mut self, len: usize) -> Result<(), JavaError> {
        self.take(len).map(|_| ())
    }
}

fn skip_count(reader: &mut Reader<'_>, count: usize, size: usize) -> Result<(), JavaError> {
    let bytes = count.checked_mul(size).ok_or(JavaError::Truncated)?;
    reader.skip(bytes)
}

fn skip_attributes(reader: &mut Reader<'_>, count: usize) -> Result<(), JavaError> {
    for _ in 0..count {
        let _name = reader.u2()?;
        let len = reader.u4()? as usize;
        reader.skip(len)?;
    }
    Ok(())
}

fn cp_utf8<'a>(
    cp: &[Cp<'a>],
    cp_count: usize,
    index: u16,
) -> Result<&'a [u8], JavaError> {
    let idx = index as usize;
    if idx == 0 || idx >= cp_count || idx >= cp.len() {
        return Err(JavaError::BadConstantPoolIndex);
    }
    match cp[idx] {
        Cp::Utf8(text) => Ok(text),
        _ => Err(JavaError::ExpectedUtf8),
    }
}

impl<'a> Class<'a> {
    fn parse(data: &'a [u8]) -> Result<Self, JavaError> {
        let mut reader = Reader::new(data);
        if reader.u4()? != 0xCAFE_BABE {
            return Err(JavaError::BadMagic);
        }
        let _minor = reader.u2()?;
        let _major = reader.u2()?;

        let cp_count = reader.u2()? as usize;
        if cp_count == 0 || cp_count > MAX_CP {
            return Err(JavaError::TooManyConstants);
        }

        let mut cp = [Cp::Empty; MAX_CP];
        let mut index = 1;
        while index < cp_count {
            let tag = reader.u1()?;
            cp[index] = match tag {
                1 => {
                    let len = reader.u2()? as usize;
                    Cp::Utf8(reader.take(len)?)
                }
                3 | 4 => {
                    reader.skip(4)?;
                    Cp::Empty
                }
                5 | 6 => {
                    reader.skip(8)?;
                    // Long y Double ocupan dos slots de constant pool.
                    index += 1;
                    Cp::Empty
                }
                7 => Cp::Class(reader.u2()?),
                8 => Cp::String(reader.u2()?),
                9 => Cp::Fieldref {
                    class: reader.u2()?,
                    name_type: reader.u2()?,
                },
                10 => Cp::Methodref {
                    class: reader.u2()?,
                    name_type: reader.u2()?,
                },
                11 => {
                    // InterfaceMethodref: no se usa en este subconjunto.
                    let _class = reader.u2()?;
                    let _name_type = reader.u2()?;
                    Cp::Empty
                }
                12 => Cp::NameAndType {
                    name: reader.u2()?,
                    descriptor: reader.u2()?,
                },
                15 => {
                    reader.skip(3)?;
                    Cp::Empty
                }
                16 => {
                    reader.skip(2)?;
                    Cp::Empty
                }
                17 | 18 => {
                    reader.skip(4)?;
                    Cp::Empty
                }
                19 | 20 => {
                    reader.skip(2)?;
                    Cp::Empty
                }
                other => return Err(JavaError::UnsupportedConstant(other)),
            };
            index += 1;
        }

        let _access_flags = reader.u2()?;
        let _this_class = reader.u2()?;
        let _super_class = reader.u2()?;

        let interfaces = reader.u2()? as usize;
        skip_count(&mut reader, interfaces, 2)?;

        let fields = reader.u2()? as usize;
        for _ in 0..fields {
            reader.skip(6)?;
            let attrs = reader.u2()? as usize;
            skip_attributes(&mut reader, attrs)?;
        }

        let methods = reader.u2()? as usize;
        let mut method_count = 0usize;
        let mut main = None;
        for _ in 0..methods {
            let access = reader.u2()?;
            let name_index = reader.u2()?;
            let descriptor_index = reader.u2()?;
            let attrs = reader.u2()? as usize;

            let is_main = cp_utf8(&cp, cp_count, name_index)? == b"main"
                && cp_utf8(&cp, cp_count, descriptor_index)? == b"([Ljava/lang/String;)V";

            let mut code = None;
            for _ in 0..attrs {
                let attr_name = reader.u2()?;
                let attr_len = reader.u4()? as usize;
                let end = reader
                    .pos
                    .checked_add(attr_len)
                    .ok_or(JavaError::BadAttribute)?;

                if cp_utf8(&cp, cp_count, attr_name)? == b"Code" {
                    let max_stack = reader.u2()?;
                    let max_locals = reader.u2()?;
                    let code_len = reader.u4()? as usize;
                    let code_bytes = reader.take(code_len)?;
                    let exception_count = reader.u2()? as usize;
                    skip_count(&mut reader, exception_count, 8)?;
                    let code_attrs = reader.u2()? as usize;
                    skip_attributes(&mut reader, code_attrs)?;
                    code = Some(Method {
                        code: code_bytes,
                        max_stack,
                        max_locals,
                    });
                } else {
                    reader.skip(attr_len)?;
                }

                if reader.pos != end {
                    return Err(JavaError::BadAttribute);
                }
            }

            method_count += 1;
            if main.is_none() && is_main && access & ACC_STATIC != 0 {
                main = Some(code.ok_or(JavaError::MainWithoutCode)?);
            }
        }

        let class_attributes = reader.u2()? as usize;
        skip_attributes(&mut reader, class_attributes)?;

        if reader.pos != data.len() {
            return Err(JavaError::Truncated);
        }

        Ok(Self {
            cp,
            cp_count,
            method_count,
            main: main.ok_or(JavaError::NoMain)?,
        })
    }

    fn entry(&self, index: u16) -> Result<Cp<'a>, JavaError> {
        let idx = index as usize;
        if idx == 0 || idx >= self.cp_count || idx >= self.cp.len() {
            return Err(JavaError::BadConstantPoolIndex);
        }
        Ok(self.cp[idx])
    }

    fn class_name(&self, index: u16) -> Result<&'a [u8], JavaError> {
        match self.entry(index)? {
            Cp::Class(name) => cp_utf8(&self.cp, self.cp_count, name),
            _ => Err(JavaError::ExpectedClass),
        }
    }

    fn string(&self, index: u16) -> Result<&'a [u8], JavaError> {
        match self.entry(index)? {
            Cp::String(text) => cp_utf8(&self.cp, self.cp_count, text),
            _ => Err(JavaError::ExpectedString),
        }
    }

    fn name_and_type(&self, index: u16) -> Result<(&'a [u8], &'a [u8]), JavaError> {
        match self.entry(index)? {
            Cp::NameAndType { name, descriptor } => Ok((
                cp_utf8(&self.cp, self.cp_count, name)?,
                cp_utf8(&self.cp, self.cp_count, descriptor)?,
            )),
            _ => Err(JavaError::ExpectedNameAndType),
        }
    }

    fn field_ref(&self, index: u16) -> Result<(&'a [u8], &'a [u8], &'a [u8]), JavaError> {
        match self.entry(index)? {
            Cp::Fieldref { class, name_type } => {
                let (name, descriptor) = self.name_and_type(name_type)?;
                Ok((self.class_name(class)?, name, descriptor))
            }
            _ => Err(JavaError::ExpectedFieldref),
        }
    }

    fn method_ref(&self, index: u16) -> Result<(&'a [u8], &'a [u8], &'a [u8]), JavaError> {
        match self.entry(index)? {
            Cp::Methodref { class, name_type } => {
                let (name, descriptor) = self.name_and_type(name_type)?;
                Ok((self.class_name(class)?, name, descriptor))
            }
            _ => Err(JavaError::ExpectedMethodref),
        }
    }
}

fn read_u1(code: &[u8], pc: &mut usize) -> Result<u8, JavaError> {
    if *pc >= code.len() {
        return Err(JavaError::Truncated);
    }
    let value = code[*pc];
    *pc += 1;
    Ok(value)
}

fn read_u2(code: &[u8], pc: &mut usize) -> Result<u16, JavaError> {
    let hi = read_u1(code, pc)?;
    let lo = read_u1(code, pc)?;
    Ok(u16::from_be_bytes([hi, lo]))
}

fn push<'a>(
    stack: &mut [Option<Value<'a>>; MAX_OPERAND_STACK],
    sp: &mut usize,
    value: Value<'a>,
) -> Result<(), JavaError> {
    if *sp >= MAX_OPERAND_STACK {
        return Err(JavaError::StackOverflow);
    }
    stack[*sp] = Some(value);
    *sp += 1;
    Ok(())
}

fn pop<'a>(
    stack: &mut [Option<Value<'a>>; MAX_OPERAND_STACK],
    sp: &mut usize,
) -> Result<Value<'a>, JavaError> {
    if *sp == 0 {
        return Err(JavaError::StackUnderflow);
    }
    *sp -= 1;
    stack[*sp].take().ok_or(JavaError::StackUnderflow)
}

/// Interpreta el `main` del class file y escribe su salida en la consola.
pub fn execute(data: &[u8], console: &mut Console) -> Result<Report, JavaError> {
    let class = Class::parse(data)?;
    let mut stack = [None; MAX_OPERAND_STACK];
    let mut sp = 0usize;
    let mut pc = 0usize;
    let mut instructions = 0usize;
    let mut output_bytes = 0usize;

    while pc < class.main.code.len() {
        let opcode = read_u1(class.main.code, &mut pc)?;
        instructions += 1;
        match opcode {
            OP_NOP => {}
            OP_LDC => {
                let index = read_u1(class.main.code, &mut pc)? as u16;
                let text = class.string(index)?;
                push(&mut stack, &mut sp, Value::Str(text))?;
            }
            OP_LDC_W => {
                let index = read_u2(class.main.code, &mut pc)?;
                let text = class.string(index)?;
                push(&mut stack, &mut sp, Value::Str(text))?;
            }
            OP_GETSTATIC => {
                let index = read_u2(class.main.code, &mut pc)?;
                let (class_name, field, descriptor) = class.field_ref(index)?;
                if class_name == b"java/lang/System"
                    && field == b"out"
                    && descriptor == b"Ljava/io/PrintStream;"
                {
                    push(&mut stack, &mut sp, Value::PrintStream)?;
                } else {
                    return Err(JavaError::UnsupportedField);
                }
            }
            OP_INVOKEVIRTUAL => {
                let index = read_u2(class.main.code, &mut pc)?;
                let (class_name, method, descriptor) = class.method_ref(index)?;
                if class_name != b"java/io/PrintStream"
                    || descriptor != b"(Ljava/lang/String;)V"
                    || (method != b"println" && method != b"print")
                {
                    return Err(JavaError::UnsupportedMethod);
                }

                let value = pop(&mut stack, &mut sp)?;
                let text = match value {
                    Value::Str(text) => text,
                    Value::PrintStream => return Err(JavaError::StackUnderflow),
                };
                // El primer pop es el argumento String; el receptor PrintStream
                // sigue debajo en la pila.
                match pop(&mut stack, &mut sp)? {
                    Value::PrintStream => {}
                    _ => return Err(JavaError::UnsupportedMethod),
                }

                let text = str::from_utf8(text).map_err(|_| JavaError::InvalidUtf8)?;
                console.write_text(text);
                if method == b"println" {
                    console.newline();
                }
                output_bytes += text.len();
            }
            OP_RETURN => {
                return Ok(Report {
                    constants: class.cp_count,
                    methods: class.method_count,
                    instructions,
                    output_bytes,
                });
            }
            other => return Err(JavaError::UnsupportedOpcode(other)),
        }
    }

    Err(JavaError::NoReturn)
}
