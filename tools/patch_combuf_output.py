#!/usr/bin/env python3
"""Semantic fixes the CommBufferClass translation needs. Usage: IN.rs OUT.rs

1. **Mono output.** cpp2rust lowers the variadic `Mono_Printf` calls to
   `Mono_Printf_4(fmt, Box<[VaArg]>)` with no definition, and the plain
   mono entry points to suffixed externs. Restored here: a small
   formatter for the used conversions (`%d`/`%s` with width and `-`
   flags, plain text) forwarding to the crate recorder, plus
   `Mono_Clear_Screen_3`/`Mono_Set_Cursor_5` forwarding to the same
   recorder the C++ stub TU uses.
2. **`ConnectionClass::Command_Name`** (defined in `combufstub.cpp`,
   the harness TU) is restored over the crate's name buffer, matching
   the stub's `C%d` spelling.
3. **Field visibility.** The shipped fields are private; the patch
   widens them so the crate ABI snapshot can read queue state (the
   C++ harness reads the same fields under `#define private public`).
4. **Sprintf `%s` arguments.** `libcshim::CrtArg` has no
   `From<*mut c_char>`; the `Command_Name`/`DebugNames` arguments become
   `CrtArg::Str`.
5. **Unsigned `%d` sprintf arguments.** Cast to `i32` (the shipped\n   varargs pass them as `int`).\n6. **Destructor.** cpp2rust drops `~CommBufferClass`; restored as
   `destroy`, freeing every buffer with its shipped length.
"""
import sys
from pathlib import Path

MONO_SUPPORT = '''
/// C varargs, lowered by cpp2rust to a `Box<[VaArg]>` at the
/// `Mono_Printf` call sites in the mono debug printers.
pub enum VaArg {
    Int(i64),
    UInt(u64),
    Str(*const c_char),
}

impl From<i32> for VaArg {
    fn from(value: i32) -> Self { VaArg::Int(value as i64) }
}

impl From<u32> for VaArg {
    fn from(value: u32) -> Self { VaArg::UInt(value as u64) }
}

impl From<u64> for VaArg {
    fn from(value: u64) -> Self { VaArg::UInt(value) }
}

impl From<*mut c_char> for VaArg {
    fn from(value: *mut c_char) -> Self { VaArg::Str(value as *const c_char) }
}

fn mono_pad(out: &mut Vec<u8>, text: &[u8], width: usize, left: bool) {
    if left {
        out.extend_from_slice(text);
        for _ in text.len()..width { out.push(b' '); }
    } else {
        for _ in text.len()..width { out.push(b' '); }
        out.extend_from_slice(text);
    }
}

/// The variadic `Mono_Printf` (`MONOC.H`): formats the used conversions
/// and forwards the text to the crate recorder, exactly as the C++
/// side's `combufstub.cpp` definition does with vsnprintf.
pub unsafe fn Mono_Printf_4(mut fmt: *const c_char, args: Box<[VaArg]>) -> i32 {
    let mut out: Vec<u8> = Vec::new();
    let mut argi: usize = 0;
    let bytes = unsafe { std::ffi::CStr::from_ptr(fmt) }.to_bytes();
    let mut i: usize = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 1 < bytes.len() {
            let mut j = i + 1;
            let mut left = false;
            if bytes[j] == b'-' { left = true; j += 1; }
            let mut width: usize = 0;
            while j < bytes.len() && bytes[j].is_ascii_digit() {
                width = width * 10 + (bytes[j] - b'0') as usize;
                j += 1;
            }
            if j >= bytes.len() { break; }
            match bytes[j] {
                b'd' | b'x' => {
                    let v: i64 = match args.get(argi) {
                        Some(VaArg::Int(v)) => *v,
                        Some(VaArg::UInt(v)) => *v as i64,
                        _ => 0,
                    };
                    argi += 1;
                    let text = if bytes[j] == b'd' {
                        (v as i32).to_string()
                    } else {
                        format!("{:x}", v as u32)
                    };
                    mono_pad(&mut out, text.as_bytes(), width, left);
                    i = j + 1;
                }
                b's' => {
                    let p: *const c_char = match args.get(argi) {
                        Some(VaArg::Str(p)) => *p,
                        _ => std::ptr::null(),
                    };
                    argi += 1;
                    let text: &[u8] = if p.is_null() {
                        b""
                    } else {
                        unsafe { std::ffi::CStr::from_ptr(p) }.to_bytes()
                    };
                    mono_pad(&mut out, text, width, left);
                    i = j + 1;
                }
                b'%' => { out.push(b'%'); i = j + 1; }
                _ => { out.push(bytes[i]); i += 1; }
            }
        } else {
            out.push(bytes[i]);
            i += 1;
        }
    }
    out.push(0);
    let _ = unsafe { crate::cnc_combuf_mono_printf_text(out.as_ptr() as *const c_char) };
    (out.len() - 1) as i32
}

pub unsafe fn Mono_Clear_Screen_3() {
    crate::cnc_combuf_mono_clear();
}

pub unsafe fn Mono_Set_Cursor_5(mut x: i32, mut y: i32) {
    crate::cnc_combuf_mono_set_cursor(x, y);
}
'''

COMMAND_NAME = '''
impl ConnectionClass {
    pub unsafe fn Command_Name(command: i32) -> *mut c_char {
        crate::combuf_command_name(command)
    }
}
'''

DESTROY = '''    /// `CommBufferClass::~CommBufferClass` (COMBUF.CPP). cpp2rust drops
    /// the destructor; restored here because the harness deletes queues
    /// on both halves. Buffers were allocated as forgotten Vecs of the
    /// shipped lengths, so they are reclaimed the same way.
    pub unsafe fn destroy(this: *mut Self) {
        let mut i: i32 = 0;
        i = 0;
        while ((i) < ((*this).MaxSend)) {
            let q = (*this).SendQueue.offset((i) as isize);
            if !(*q).Buffer.is_null() {
                let _ = Vec::from_raw_parts((*q).Buffer, ((*this).MaxPacketSize) as usize, ((*this).MaxPacketSize) as usize);
                (*q).Buffer = std::ptr::null_mut();
            }
            if !(*q).ExtraBuffer.is_null() {
                let _ = Vec::from_raw_parts((*q).ExtraBuffer, ((*this).MaxExtraSize) as usize, ((*this).MaxExtraSize) as usize);
                (*q).ExtraBuffer = std::ptr::null_mut();
            }
            i += 1;
        }
        i = 0;
        while ((i) < ((*this).MaxReceive)) {
            let q = (*this).ReceiveQueue.offset((i) as isize);
            if !(*q).Buffer.is_null() {
                let _ = Vec::from_raw_parts((*q).Buffer, ((*this).MaxPacketSize) as usize, ((*this).MaxPacketSize) as usize);
                (*q).Buffer = std::ptr::null_mut();
            }
            if !(*q).ExtraBuffer.is_null() {
                let _ = Vec::from_raw_parts((*q).ExtraBuffer, ((*this).MaxExtraSize) as usize, ((*this).MaxExtraSize) as usize);
                (*q).ExtraBuffer = std::ptr::null_mut();
            }
            i += 1;
        }
        if !((*this).SendQueue).is_null() {
            let _ = Vec::from_raw_parts((*this).SendQueue, ((*this).MaxSend) as usize, ((*this).MaxSend) as usize);
            (*this).SendQueue = std::ptr::null_mut();
        }
        if !((*this).ReceiveQueue).is_null() {
            let _ = Vec::from_raw_parts((*this).ReceiveQueue, ((*this).MaxReceive) as usize, ((*this).MaxReceive) as usize);
            (*this).ReceiveQueue = std::ptr::null_mut();
        }
        if !((*this).SendIndex).is_null() {
            let _ = Vec::from_raw_parts((*this).SendIndex, ((*this).MaxSend) as usize, ((*this).MaxSend) as usize);
            (*this).SendIndex = std::ptr::null_mut();
        }
        if !((*this).ReceiveIndex).is_null() {
            let _ = Vec::from_raw_parts((*this).ReceiveIndex, ((*this).MaxReceive) as usize, ((*this).MaxReceive) as usize);
            (*this).ReceiveIndex = std::ptr::null_mut();
        }
    }
'''


def main() -> int:
    if len(sys.argv) != 3:
        print(__doc__)
        return 2
    src, dst = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()

    anchor = "use std::ffi::{c_char, c_void};\n"
    if text.count(anchor) != 1:
        raise SystemExit("patch_combuf: use anchor not found once")
    text = text.replace(anchor, anchor + MONO_SUPPORT, 1)

    anchor = "pub struct ConnectionClass {}\n"
    if text.count(anchor) != 1:
        raise SystemExit("patch_combuf: ConnectionClass struct not found once")
    text = text.replace(anchor, anchor + COMMAND_NAME, 1)

    anchor = "impl CommBufferClass {\n"
    if text.count(anchor) != 1:
        raise SystemExit("patch_combuf: CommBufferClass impl not found once")
    text = text.replace(anchor, anchor + DESTROY, 1)

    # 3. Widen CommBufferClass fields (scoped to its struct).
    import re
    m = re.search(r"pub struct CommBufferClass \{.*?\n\}\n", text, re.S)
    if m is None:
        raise SystemExit("patch_combuf: CommBufferClass struct not found")
    body = m.group(0)
    widened, n = re.subn(r"(?m)^(    )(?!pub )(\w+):", r"\1pub \2:", body)
    if n != 21:
        raise SystemExit(f"patch_combuf: widened {n} fields, want 21")
    text = text[:m.start()] + widened + text[m.end():]

    # sprintf %s arguments are CrtArg::Str (libcshim has no
    # From<*mut c_char>): the Command_Name and DebugNames arguments.
    text, n = re.subn(
        r"\(unsafe \{ ConnectionClass::Command_Name\(\(\(\*hdr\)\.Code as i32\)\) \}\)\s*\.into\(\),",
        r"CrtArg::Str((unsafe { ConnectionClass::Command_Name(((*hdr).Code as i32)) }) as *const c_char),",
        text)
    if n != 2:
        raise SystemExit(f"patch_combuf: Command_Name sprintf args found {n}, want 2")
    text, n = re.subn(
        r"\(\*\(\*this\)\s*\.DebugNames\s*\.offset\(\(\(val\) - \(\(\*this\)\.DebugNameStart\)\) as isize\)\)\s*\.into\(\),",
        r"CrtArg::Str((*(*this).DebugNames.offset(((val) - ((*this).DebugNameStart)) as isize)) as *const c_char),",
        text)
    if n != 2:
        raise SystemExit(f"patch_combuf: DebugNames sprintf args found {n}, want 2")

    # %d sprintf arguments fed unsigned values render through
    # libcshim's fallback as "{spec}{v}" (e.g. "%442"); the shipped
    # varargs pass them as int, so cast at the call sites.
    for pat, want in (
        (r"\(\(\*hdr\)\.PacketID\)\.into\(\)", None),
        (r"\(\(\*\(\*this\)\.SendQueue\.offset\(\(i\) as isize\)\)\.SendCount\)\.into\(\)", None),
    ):
        text, n = re.subn(pat, lambda m: m.group(0).replace(").into()", " as i32).into()"), text)
        if n == 0:
            raise SystemExit(f"patch_combuf: %d cast pattern not found: {pat}")

    if "Mono_Printf_4(" not in text or "Command_Name" not in text:
        raise SystemExit("patch_combuf: mono call sites missing")

    dst.write_text(text)
    print(f"{src.name} -> {dst} ({dst.stat().st_size} bytes)")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
