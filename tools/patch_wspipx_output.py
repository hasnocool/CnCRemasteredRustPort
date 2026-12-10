#!/usr/bin/env python3
"""Post-cpp2rust fixes for REDALERT/WSPIPX.CPP (cnc_wspipx).

  * flattens IPXInterfaceClass (WinsockInterfaceClass fields first,
    matching the C++ base-first layout) and widens its private fields
    for the crate ABI snapshot;
  * renames the suffixed recorder/free functions to stable names
    (the stub TU is translated first, so definitions and call sites
    share the suffixes).

Usage: patch_wspipx_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path


def replace_n(text, old, new, expected, what):
    count = text.count(old)
    if count != expected:
        raise SystemExit("patch_wspipx_output: %s occurs %d times, expected %d"
                         % (what, count, expected))
    return text.replace(old, new)


def struct_fields(text, name):
    m = re.search(r"pub struct %s \{\n(.*?)\n\}" % name, text, re.S)
    if not m:
        raise SystemExit("patch_wspipx_output: struct %s not found" % name)
    return m.group(1)


def main():
    src, dst = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()

    win_fields = struct_fields(text, "WinsockInterfaceClass")
    ipx_fields = struct_fields(text, "IPXInterfaceClass")
    # Widen IPXInterfaceClass private fields.
    widened = re.sub(r"(?m)^(    )(?!pub )(\w+):", r"\1pub \2:", ipx_fields)
    text = replace_n(text,
        "pub struct IPXInterfaceClass {\n%s\n}" % ipx_fields,
        "pub struct IPXInterfaceClass {\n%s\n%s\n}" % (win_fields, widened),
        1, "IPXInterfaceClass flatten")

    # Stable recorder/free-function names.
    for prefix in ("CNC_WSPIPX_", "cnc_wspipx_", "GetLastError_", "WSAGetLastError_",
                   "OutputDebugString_"):
        pat = re.compile(r"\b(%s[A-Za-z_]*?)_\d+\b" % re.escape(prefix.rstrip("_")))
        if prefix == "CNC_WSPIPX_":
            pat = re.compile(r"\b(CNC_WSPIPX_[A-Za-z_]+?)_\d+\b")
        text = pat.sub(r"\1", text)

    # Restore the dropped default constructors (stub TU bodies).
    text = replace_n(text,
        "impl WinsockInterfaceClass {\n",
        "impl WinsockInterfaceClass {\n"
        "pub unsafe fn construct(this: *mut Self) {\n"
        "        (&raw mut (*this).WinsockInitialised).write(false);\n"
        "        (&raw mut (*this).Socket).write(4294967295_u32);\n"
        "        (&raw mut (*this).ReceiveBuffer).write([0_u8; 1024]);\n"
        "    }\n",
        1, "WinsockInterfaceClass construct")
    text = replace_n(text,
        "impl IPXInterfaceClass {\n",
        "impl IPXInterfaceClass {\n"
        "pub unsafe fn construct(this: *mut Self) {\n"
        "        WinsockInterfaceClass::construct(this as *mut WinsockInterfaceClass);\n"
        "        (&raw mut (*this).BroadcastNet).write([255_u8; 4]);\n"
        "        (&raw mut (*this).BroadcastNode).write([255_u8; 6]);\n"
        "        (&raw mut (*this).MyNode).write([255_u8; 6]);\n"
        "        (&raw mut (*this).IPXSocketNumber).write(0_u32);\n"
        "    }\n",
        1, "IPXInterfaceClass construct")

    # SOCK_DGRAM through the libc crate: pinned literal (stub.h value).
    text = replace_n(text, "libc::SOCK_DGRAM", "2", 2, "SOCK_DGRAM literal")

    # OutputDebugString's snprintf("%s", text): route to cnc_sprintf.
    text = replace_n(text,
        """            cnc_snprintf(
                (*record_0_get_mut())
                    .LastDebug
                    .as_mut_ptr() as *mut c_char,
                ::std::mem::size_of::<[c_char; 128]>() as usize,
                c"%s".as_ptr() as *const c_char,
                (text),
            )""",
        """            cnc_sprintf(
                (*record_0_get_mut())
                    .LastDebug
                    .as_mut_ptr() as *mut c_char,
                c"%s".as_ptr(),
                Box::new([CrtArg::Str(text)]),
            )""",
        1, "snprintf %s site")

    text = replace_n(text, "libc::SOL_SOCKET", "65535", 1, "SOL_SOCKET literal")

    # Base-class upcasts (Init / Set_Socket_Options / Clear_Socket_Error).
    text, n = re.subn(r"(WinsockInterfaceClass::\w+\()(\s*this\b)",
                      r"\1\2 as *mut WinsockInterfaceClass", text)
    if n < 1:
        raise SystemExit("patch_wspipx_output: Winsock upcast sites found %d" % n)

    # Shipped NDEBUG: C assert() is a no-op in the shipped binary;
    # cpp2rust still emits Rust assert! for the eight call sites.
    text, n = re.subn(r"(?m)^[ \t]*assert!\(.*\);[ \t]*\n", "", text)
    if n != 8:
        raise SystemExit("patch_wspipx_output: assert sites stripped %d, want 8" % n)

    dst.write_text(text)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
