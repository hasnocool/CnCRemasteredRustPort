#!/usr/bin/env python3
"""Apply the closure-specific fixes the `ipxmgr_td` translation needs.

`TIBERIANDAWN/IPXMGR.CPP` is `IPXManagerClass`, translated against
`ipxmgrstub.h`. This patch supplies what that shape still needs:

1. **Stub ABI names.** cpp2rust suffixes the extern declarations with
   overload indices (`cnc_ipxmgr_queue_num_send_6`, ...); the calls are
   routed at the crate's `#[no_mangle]` symbols, the same ones the C++
   extraction links. The generated `cnc_ipxmgr_td_game_to_play_obj_*` /
   `cnc_ipxmgr_special_obj_*` functions are definitions, not externs,
   and keep their names.
2. **The default `IPXAddressClass` constructor.** cpp2rust lowers the
   inline default constructor to a zeroed `Default`; the shipped body
   builds the broadcast address, which both connection constructors
   read (the global channel passes a NULL address). Restored as
   `construct_0`, called in declaration order in both ctors.
3. **The `Winsock` global.** Declared `extern`, carries no state; the
   module only calls `Get_Connected`/`Read`. Defines the empty static
   and routes the generated receiver at it (as `patch_ipxconn_output`).
4. **Variadic `Mono_Printf`.** cpp2rust lowers calls to
   `Mono_Printf_N(fmt, Box<[VaArg]>)` with no definition. Restored here
   as a small formatter for the used conversions (`%d`, `%s`) that
   forwards the formatted text to the stub ABI recorder, matching the
   C++ side's `ipxmgrstub.cpp` definition.

Usage: patch_ipxmgr_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path

KEEP_SUFFIXED = ("cnc_ipxmgr_td_game_to_play_obj_", "cnc_ipxmgr_td_special_obj_")

DEFAULT_CTOR = '''    /// `IPXADDR.CPP`: the shipped default constructor builds the
    /// broadcast address. cpp2rust lowers the inline default constructor
    /// to a zeroed `Default`; restored here and called in declaration
    /// order by both connection constructors.
    pub unsafe fn construct_0(this: *mut Self) {
        (*this).NetworkNumber = [0xff_u8; 4];
        (*this).NodeAddress = [0xff_u8; 6];
    }
'''

WINSOCK_STATIC = '''
/// `TCPIP.H:177`'s global connection manager. The module only calls its
/// two members and the class carries no state, so the translation forms
/// it here; the C++ extraction's `ipxmgrstub.cpp` supplies the same
/// empty object.
#[allow(non_upper_case_globals)]
pub static mut WINSOCK: TcpipManagerClass = TcpipManagerClass {};
'''

MONO_SUPPORT = '''
/// C varargs, lowered by cpp2rust to a `Box<[VaArg]>` at the
/// `Mono_Printf` call sites in `Mono_Debug_Print`.
pub enum VaArg {
    Int(i64),
    UInt(u64),
    Str(*const c_char),
    Ptr(*const c_void),
    Float(f64),
}

impl From<i32> for VaArg {
    fn from(value: i32) -> Self { VaArg::Int(value as i64) }
}

impl From<u64> for VaArg {
    fn from(value: u64) -> Self { VaArg::UInt(value) }
}

impl From<u32> for VaArg {
    fn from(value: u32) -> Self { VaArg::UInt(value as u64) }
}

impl From<*mut c_char> for VaArg {
    fn from(value: *mut c_char) -> Self { VaArg::Str(value as *const c_char) }
}

/// The variadic `Mono_Printf` (`MONOC.H`), restored for the conversions
/// this unit uses (`%d`, `%s`, plain text). Formats exactly as the C++
/// side's `ipxmgrstub.cpp` definition does (vsnprintf) and forwards the
/// text to the stub ABI recorder. The `%d` conversions receive
/// `unsigned long` averages truncated to `int`, as in C.
pub unsafe fn Mono_Printf_42(mut fmt: *const c_char, args: Box<[VaArg]>) -> i32 {
    let mut out: Vec<u8> = Vec::new();
    let mut argi: usize = 0;
    let bytes = unsafe { std::ffi::CStr::from_ptr(fmt) }.to_bytes();
    let mut i: usize = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 1 < bytes.len() {
            match bytes[i + 1] {
                b'd' => {
                    let v: i64 = match args.get(argi) {
                        Some(VaArg::Int(v)) => *v,
                        Some(VaArg::UInt(v)) => *v as i64,
                        _ => 0,
                    };
                    argi += 1;
                    out.extend_from_slice((v as i32).to_string().as_bytes());
                    i += 2;
                }
                b's' => {
                    let p: *const c_char = match args.get(argi) {
                        Some(VaArg::Str(p)) => *p,
                        _ => std::ptr::null(),
                    };
                    argi += 1;
                    if !p.is_null() {
                        out.extend_from_slice(unsafe { std::ffi::CStr::from_ptr(p) }.to_bytes());
                    }
                    i += 2;
                }
                b'%' => { out.push(b'%'); i += 2; }
                _ => { out.push(bytes[i]); i += 1; }
            }
        } else {
            out.push(bytes[i]);
            i += 1;
        }
    }
    out.push(0);
    let rc = unsafe { crate::cnc_ipxmgr_td_mono_printf_text(out.as_ptr() as *const c_char) };
    let _ = rc;
    (out.len() - 1) as i32
}
'''


DESTROY = '''    /// `IPXManagerClass::~IPXManagerClass` (IPX MGR.CPP:232-271). cpp2rust
    /// drops the inline destructor; restored here because the harness
    /// deletes managers on both halves and the destructor's
    /// `Stop_Listening` call is ABI-visible. The FIXIT_CSII block is
    /// compiled out under shipped defines. Connection/global deletes
    /// free the stub objects (their dtors only free the stub Queue).
    pub unsafe fn destroy(this: *mut Self) {
        let mut i: i32 = 0;
        if ((*this).Listening) != 0 {
            IPXConnClass::Stop_Listening();
            (*this).Listening = 0;
        }
        if !((*this).GlobalChannel).is_null() {
            let p: *mut IPXGlobalConnClass = (*this).GlobalChannel;
            (*this).GlobalChannel = std::ptr::null_mut();
            drop(Box::from_raw(p));
        }
        i = 0;
        while ((i) < ((*this).NumConnections)) {
            let p: *mut IPXConnClass = (*this).Connection[(i) as usize];
            if !p.is_null() {
                (*this).Connection[(i) as usize] = std::ptr::null_mut();
                drop(Box::from_raw(p));
            }
            i += 1;
        }
        (*this).NumConnections = 0;
        if ((*this).RealMemAllocd) != 0 {
            Self::Free_RealMode_Mem(this);
            (*this).RealMemAllocd = 0;
        }
    }
'''


def assert_shape(text: str) -> None:
    for marker in ("pub struct IPXManagerClass {",
                   "pub struct IPXConnClass {",
                   "pub struct IPXGlobalConnClass {",
                   "impl IPXAddressClass {",
                   "impl IPXManagerClass {"):
        if marker not in text:
            raise SystemExit("patch_ipxmgr_td_output: %r is missing" % marker)
    for method in ("fn Init(", "fn Service(", "fn Mono_Debug_Print(",
                   "fn Alloc_RealMode_Mem(", "fn Free_RealMode_Mem("):
        if method not in text:
            raise SystemExit("patch_ipxmgr_td_output: %s did not survive" % method)


def route_externs(text: str) -> str:
    def repl(m: "re.Match[str]") -> str:
        full = m.group(0)
        if any(full.startswith(k) for k in KEEP_SUFFIXED):
            return full
        base = re.sub(r"_\d+$", "", full)
        return "crate::%s" % base
    text = re.sub(r"cnc_ipxmgr_td_[a-z0-9_]+_\d+", repl, text)
    leftover = [m.group(0) for m in re.finditer(r"cnc_ipxmgr_td_[a-z0-9_]+_\d+", text)
                if not any(m.group(0).startswith(k) for k in KEEP_SUFFIXED)]
    if leftover:
        raise SystemExit("patch_ipxmgr_td_output: suffixed stub calls survived: %s" % leftover[:3])
    return text


def route_winsock(text: str) -> str:
    m = re.search(r"Winsock_\d+", text)
    if not m:
        raise SystemExit("patch_ipxmgr_td_output: the Winsock receiver is missing")
    recv = "&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut %s))" % m.group(0)
    if recv not in text:
        raise SystemExit("patch_ipxmgr_td_output: Winsock receiver shape changed")
    text = text.replace(recv, "&raw mut WINSOCK")
    if m.group(0) in text:
        raise SystemExit("patch_ipxmgr_td_output: an unresolved Winsock survived")
    return text


def restore_default_ctor(text: str) -> str:
    anchor = "impl IPXAddressClass {\n    pub unsafe fn Set_Address_2"
    if anchor not in text:
        raise SystemExit("patch_ipxmgr_td_output: Set_Address_2 anchor missing")
    text = text.replace(anchor, "impl IPXAddressClass {\n" + DEFAULT_CTOR + "    pub unsafe fn Set_Address_2", 1)

    conn_anchor = "        if !(address).is_null() {\n            (*this).Address = (*address);"
    if conn_anchor not in text:
        raise SystemExit("patch_ipxmgr_td_output: IPXConnClass address anchor missing")
    text = text.replace(conn_anchor,
                        "        IPXAddressClass::construct_0(&raw mut (*this).Address);\n" + conn_anchor, 1)

    glob_anchor = "        (*this).ID = 0;\n        (unsafe { cnc_strcpy((*this).Name.as_mut_ptr(), c\"\".as_ptr()) });"
    if glob_anchor not in text:
        raise SystemExit("patch_ipxmgr_td_output: IPXGlobalConnClass anchor missing")
    text = text.replace(glob_anchor,
                        "        IPXAddressClass::construct_0(&raw mut (*this).Address);\n" + glob_anchor, 1)
    return text

def pack_ipx_flags(text: str) -> str:
    # IPXMGR.H:257-259: three `unsigned int :1` in one word, in
    # declaration order, immediately before Glb_MaxPacketLen (offset 4).
    fields = (("IPXStatus", 0), ("Listening", 1), ("RealMemAllocd", 2))
    bits = dict(fields)
    old = "    IPXStatus: u32,\n    Listening: u32,\n    RealMemAllocd: u32,\n"
    if text.count(old) != 1:
        raise SystemExit("patch_ipxmgr_td_output: IPXManagerClass bitfield word not found")
    text = text.replace(old, "    IPXFlags: u32,\n", 1)
    writes = "".join("        (&raw mut (*this).%s).write(0_u32);\n" % n for n, _ in fields)
    if text.count(writes) != 1:
        raise SystemExit("patch_ipxmgr_td_output: IPXManagerClass zero-writes %d != 1" % text.count(writes))
    text = text.replace(writes, "        (&raw mut (*this).IPXFlags).write(0_u32);\n")

    def assign(m):
        field, rhs = m.group(1), m.group(2).strip()
        bit = bits[field]
        return ("(*this).IPXFlags = ((*this).IPXFlags & !%d_u32) | "
                "((((%s) as u32) & 1) << %d);" % (1 << bit, rhs, bit))

    text, n = re.subn(r"\(\*this\)\.(%s)\s*=\s*([^;]+);" % "|".join(n for n, _ in fields), assign, text)
    if n != 11:
        raise SystemExit("patch_ipxmgr_td_output: IPX bitfield assignments %d != 11" % n)
    for name, bit in fields:
        text = re.sub(r"\(\*this\)\.%s\b" % name,
                      lambda m, b=bit: "(((*this).IPXFlags >> %d) & 1)" % b, text)
    if re.search(r"\.(%s)\b" % "|".join(n for n, _ in fields), text):
        raise SystemExit("patch_ipxmgr_td_output: a widened IPX bitfield survived")
    text += "\nconst _: () = assert!(std::mem::offset_of!(IPXManagerClass, Glb_MaxPacketLen) == 4);\n"
    return text


def cast_avg_response_time(text: str) -> str:
    old = "return (unsafe { crate::cnc_ipxmgr_td_queue_avg_response_time((*this).ScriptSlot) });"
    new = "return (unsafe { crate::cnc_ipxmgr_td_queue_avg_response_time((*this).ScriptSlot) } as u32);"
    if text.count(old) != 1:
        raise SystemExit("patch_ipxmgr_td_output: Avg_Response_Time cast anchor missing")
    return text.replace(old, new, 1)


def main() -> int:
    if len(sys.argv) != 3:
        print("usage: patch_ipxmgr_td_output.py IN.rs OUT.rs", file=sys.stderr)
        return 2
    text = Path(sys.argv[1]).read_text()
    assert_shape(text)
    text = route_externs(text)
    text = route_winsock(text)
    text = restore_default_ctor(text)
    text = cast_avg_response_time(text)
    init_anchor = "pub unsafe fn Init(this: *mut Self) -> i32 {"
    if init_anchor not in text:
        raise SystemExit("patch_ipxmgr_td_output: Init anchor missing")
    text = text.replace(init_anchor, DESTROY + init_anchor, 1)
    head = "use std::ffi::{c_char, c_void};\n"
    if head not in text:
        raise SystemExit("patch_ipxmgr_td_output: use-line anchor missing")
    text = text.replace(head, head + MONO_SUPPORT + WINSOCK_STATIC, 1)
    text = pack_ipx_flags(text)
    Path(sys.argv[2]).write_text(text)
    print("patch_ipxmgr_td_output: externs routed, Winsock formed, "
          "IPXAddressClass default ctor restored, Mono_Printf restored")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
