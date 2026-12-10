#!/usr/bin/env python3
"""Post-cpp2rust fixes for REDALERT/TENMGR.CPP (cnc_tenmgr).

  * widens TenConnManClass's private fields for the snapshot;
  * restores the dropped TenConnManClass constructor and the
    CommBufferClass destructor body;
  * makes the virtual override methods public;
  * renames the suffixed recorder/free functions to stable names
    (the stub TU is translated first, so definitions and call
    sites share the suffixes);
  * reroutes snprintf sites to cnc_sprintf, sscanf to the
    crate-local cnc_sscanf, and libc stdio calls to the
    cnc_support shims (plus crate-local cnc_fprintf).

Usage: patch_tenmgr_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path


def replace_n(text, old, new, expected, what):
    count = text.count(old)
    if count != expected:
        raise SystemExit("patch_tenmgr_output: %s occurs %d times, expected %d"
                         % (what, count, expected))
    return text.replace(old, new)


def main():
    src, dst = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()

    # Widen TenConnManClass private fields (scoped to its struct).
    m = re.search(r"pub struct TenConnManClass \{.*?\n\}\n", text, re.S)
    if m is None:
        raise SystemExit("patch_tenmgr_output: TenConnManClass struct not found")
    body = m.group(0)
    widened, n = re.subn(r"(?m)^(    )(?!pub )(\w+):", r"\1pub \2:", body)
    if n != 4:
        raise SystemExit("patch_tenmgr_output: widened %d fields, want 4" % n)
    text = text[:m.start()] + widened + text[m.end():]

    # TenConnManClass default constructor (cpp2rust drops it).
    text = replace_n(text,
        "impl TenConnManClass {\n",
        "impl TenConnManClass {\n"
        "pub unsafe fn construct(this: *mut Self) {\n"
        "        (&raw mut (*this).IsHost).write(0_i32);\n"
        "        let mut __gq: *mut CommBufferClass = Box::leak(Box::new(std::mem::zeroed()));\n"
        "        CommBufferClass::construct(__gq, 1, 50, ::std::mem::size_of::<GlobalPacketType>() as i32, 4);\n"
        "        (&raw mut (*this).GlobalQueue).write(__gq);\n"
        "        let mut __pq: *mut CommBufferClass = Box::leak(Box::new(std::mem::zeroed()));\n"
        "        CommBufferClass::construct(__pq, 1, 50, (*Session_2_get()).TenSize, 4);\n"
        "        (&raw mut (*this).PrivateQueue).write(__pq);\n"
        "        (&raw mut (*this).NumConnections).write(0_i32);\n"
        "        for i in 0..8 {\n"
        "            (&raw mut (*this).Connections[i]).write(0_i32);\n"
        "            (&raw mut (*this).ID[i]).write(0_i32);\n"
        "            (&raw mut (*this).Names[i][0]).write(0 as c_char);\n"
        "        }\n"
        "    }\n"
        "pub unsafe fn destruct(this: *mut Self) {\n"
        "        (unsafe { tenArExitArena() });\n"
        "        if !((*this).GlobalQueue).is_null() {\n"
        "            CommBufferClass::destruct((*this).GlobalQueue);\n"
        "            drop(Box::from_raw((*this).GlobalQueue));\n"
        "        }\n"
        "        if !((*this).PrivateQueue).is_null() {\n"
        "            CommBufferClass::destruct((*this).PrivateQueue);\n"
        "            drop(Box::from_raw((*this).PrivateQueue));\n"
        "        }\n"
        "    }\n",
        1, "TenConnManClass construct/destruct")

    # CommBufferClass destructor body (cpp2rust drops it).
    text = replace_n(text,
        "impl CommBufferClass {\n",
        "impl CommBufferClass {\n"
        "pub unsafe fn destruct(this: *mut Self) {\n"
        "        (*record_1_get_mut()).CommBufferDeleteCalls.postfix_inc();\n"
        "    }\n",
        1, "CommBufferClass destruct")

    # Virtual override methods are generated private; publish them.
    text, n = re.subn(r"(?m)^unsafe fn (\w+)\(\s*&mut self", r"pub unsafe fn \1(&mut self", text)
    if n != 15:
        raise SystemExit("patch_tenmgr_output: virtual methods published %d, want 15" % n)

    # Stable recorder/free-function names.
    text = re.sub(r"\b(CNC_TENMGR_[A-Za-z_]+?)_\d+\b", r"\1", text)
    for name in ("Mono_Printf", "Prog_End", "WWMessageBox", "debugMessage",
                 "doAlert", "doIncomingPacket", "doPlayerEntered",
                 "doPregameHook", "dprintf", "hash_cstr",
                 "setDebugMsgRoutine", "setExitRoutine", "tenArExitArena",
                 "tenArIdleArena", "tenArInitArena", "tenArReturnGameOptions",
                 "tenArReturnPlayerOptions", "tenArSendToOtherPlayers",
                 "tenArUnreliableSendToOtherPlayers", "tenArSendToPlayer",
                 "tenArUnreliableSendToPlayer", "tenArSetAlertMessageRoutine",
                 "tenArSetPregameHookRoutine", "tenArSetIncomingPacketRoutine",
                 "tenArSetPlayerEnteredRoutine", "tenArSetOption",
                 "terminateApp", "verifyNoErr", "verify"):
        text = re.sub(r"\b(%s)_\d+\b" % name, r"\1", text)

    # sscanf -> crate-local cnc_sscanf (arg via CrtArg::Str).
    text = replace_n(text, "sscanf_52(", "cnc_sscanf(", 1, "sscanf rename")
    text = replace_n(text,
        "Box::new([(typeToken.as_mut_ptr()).into()])",
        "Box::new([CrtArg::Str(typeToken.as_mut_ptr())])",
        1, "sscanf arg")

    # libc stdio -> support shims / crate-local cnc_fprintf.
    text = text.replace("libc::fopen(", "cnc_fopen(")
    text = text.replace("libc::fclose(", "cnc_fclose(")
    text = text.replace("libc::fprintf(", "cnc_fprintf(")
    text = text.replace("*mut ::libc::FILE", "*mut c_void")

    # Mono_Printf's variable-format snprintf site -> cnc_sprintf.
    def _fmt_repl(m):
        return ('cnc_sprintf(%s, %s, '
                'Box::new([CrtArg::Str(%s)]))' % (m.group(1), m.group(2), m.group(3)))
    text, n = re.subn(
        r"cnc_snprintf\(\s*(.+?),\s*::std::mem::size_of::<\[c_char; \d+\]>\(\) as usize,\s*(\w+) as \*const c_char,\s*(.+?),\s*\)",
        _fmt_repl, text, flags=re.S)
    if n != 1:
        raise SystemExit("patch_tenmgr_output: snprintf fmt sites patched %d, want 1" % n)

    # snprintf("%s") sites -> cnc_sprintf (five stub sites).
    def _sprintf_repl(m):
        return ('cnc_sprintf(%s, c"%%s".as_ptr(), '
                'Box::new([CrtArg::Str(%s)]))' % (m.group(1), m.group(2)))
    text, n = re.subn(
        r"cnc_snprintf\(\s*(.+?),\s*::std::mem::size_of::<\[c_char; \d+\]>\(\) as usize,\s*c\"%s\"\.as_ptr\(\) as \*const c_char,\s*(.+?),\s*\)",
        _sprintf_repl, text, flags=re.S)
    if n != 4:
        raise SystemExit("patch_tenmgr_output: snprintf sites patched %d, want 4" % n)

    text = replace_n(text, "return ((Default::default()) as i32);",
                     "return (0_i32);", 1, "Connection_Address null return")
    text = replace_n(text, "cpp2rust_exit(0);",
                     "std::process::exit(0);", 1, "terminateApp exit")

    dst.write_text(text)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
