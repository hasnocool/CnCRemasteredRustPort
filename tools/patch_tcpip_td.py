#!/usr/bin/env python3
"""Semantic fixes the TcpipManagerClass translation needs. Usage: IN.rs OUT.rs

1. **Publish the fields.** cpp2rust lowers the private members of
   `TcpipManagerClass` (and its private nested `HostType` /
   `InternetBufferType`) without `pub`; the C ABI snapshot and the
   harness setup need them, as in `patch_ccdde_output.py`.
2. **Shipped constant values.** cpp2rust substitutes the host libc
   values for `SOL_SOCKET` (1 here, 0xffff shipped) and `SO_ERROR`
   (4 here, 0x1007 shipped); the remaining substituted constants
   (`AF_INET`, `SOCK_DGRAM`, `IPPROTO_TCP`, `TCP_NODELAY`) already
   match the shipped values and are pinned to literals too, so the
   recorder captures the shipped numbers on every host.
3. **Constructor/destructor.** The normaliser drops the shipped
   constructor (`TCPIP.CPP (TD) ctor`) and destructor (`TCPIP.CPP (TD) dtor`);
   they are restored verbatim as `construct`/`destroy` methods.
4. **switch! lowered** to `match` (the display patch shape): the
   fallthrough `WM_UDPASYNCEVENT` arm keeps its while-loop `break`.
5. The empty `register_static_destructor` the normaliser leaves in
   the `Winsock` static init is dropped (step 3 restores the real
   destructor), and the init-globals move of the non-`Copy`
   `Winsock` becomes a reference touch.
"""
import re
import sys
from pathlib import Path

FIELDS = (
    "WinsockInitialised", "WinsockInfo", "ListenSocket", "ConnectSocket",
    "UDPSocket", "ClientIPAddress", "Async", "HostBuff", "ClientName",
    "ReceiveBuffer", "IsServer", "Connected", "Server", "HostAddress",
    "ConnectStatus", "UseUDP", "UDPIPAddress", "SocketReceiveBuffer",
    "SocketSendBuffer", "ReceiveBuffers", "TransmitBuffers", "TXBufferHead",
    "TXBufferTail", "RXBufferHead", "RXBufferTail",
)

LIBC_VALUES = {
    "AF_INET": "2",
    "SOCK_DGRAM": "2",
    "IPPROTO_TCP": "6",
    "TCP_NODELAY": "1",
    "SOL_SOCKET": "65535",
    "SO_ERROR": "4103",
}


def fix_switch(text: str, opener: str) -> str:
    """Lower one `switch!(match X { ... });` to a plain `match`."""
    lines = text.split("\n")
    out = []
    in_switch = False
    depth = 0
    switches = 0
    for line in lines:
        if not in_switch and opener in line:
            line = line.replace(opener, opener.replace("switch!(match", "match"))
            in_switch = True
            switches += 1
            depth = line.count("{") - line.count("}")
            out.append(line)
            continue
        if in_switch:
            depth += line.count("{") - line.count("}")
            if depth <= 0 and line.strip() == "});":
                indent = line[:len(line) - len(line.lstrip())]
                line = indent + "}"
                in_switch = False
            out.append(line)
            continue
        out.append(line)
    if switches != 1:
        raise SystemExit(f"patch_tcpip_td: expected 1 switch for {opener!r}, found {switches}")
    if in_switch:
        raise SystemExit("patch_tcpip_td: unterminated switch")
    return "\n".join(out)


def main() -> int:
    if len(sys.argv) != 3:
        print("usage: patch_tcpip.py IN.rs OUT.rs", file=sys.stderr)
        return 2
    text = Path(sys.argv[1]).read_text()

    def sub(pattern, repl, label, count=None):
        nonlocal text
        new, n = re.subn(pattern, repl, text, flags=re.MULTILINE)
        if n == 0:
            raise SystemExit(f"patch_tcpip_td: no match for {label}")
        if count is not None and n != count:
            raise SystemExit(f"patch_tcpip_td: {label}: expected {count}, got {n}")
        text = new
        return n

    # 1. Publish the nested record types.
    sub(r"^struct TcpipManagerClass_HostType \{", "pub struct TcpipManagerClass_HostType {", "HostType pub", 1)
    sub(r"^struct TcpipManagerClass_InternetBufferType \{",
        "pub struct TcpipManagerClass_InternetBufferType {", "InternetBufferType pub", 1)

    # 2. Publish TcpipManagerClass fields (one `pub` per shipped field).
    start = text.index("pub struct TcpipManagerClass {")
    end = text.index("\n}\n", start)
    block = text[start:end]
    for field in FIELDS:
        pat = r"^(\s*)" + re.escape(field) + r":"
        block, n = re.subn(pat, r"\1pub " + field + ":", block, count=1, flags=re.MULTILINE)
        if n != 1:
            raise SystemExit(f"patch_tcpip_td: field {field} not found unpublished")
    text = text[:start] + block + text[end:]

    # 3. Shipped Winsock constant values.
    for name, value in LIBC_VALUES.items():
        sub(r"libc::" + name + r"\b", value, f"libc::{name}")

    # 4. Restore constructor/destructor before Close.
    anchor = "pub unsafe fn Close(this: *mut Self) {"
    if text.count(anchor) != 1:
        raise SystemExit("patch_tcpip_td: Close anchor not found once")
    ctor = (
        "pub unsafe fn construct(this: *mut Self) {\n"
        "        (*this).WinsockInitialised = 0;\n"
        "        (*this).Connected = 0;\n"
        "        (*this).UseUDP = 1;\n"
        "        (*this).SocketReceiveBuffer = 4096;\n"
        "        (*this).SocketSendBuffer = 4096;\n"
        "    }\n"
        "pub unsafe fn destroy(this: *mut Self) {\n"
        "        (unsafe { TcpipManagerClass::Close(this) });\n"
        "    }\n"
    )
    text = text.replace(anchor, ctor + anchor, 1)

    # 5. switch! -> match (inner UDP-event switch first, then outer).
    text = fix_switch(text, "switch!(match event {")
    text = fix_switch(text, "switch!(match message {")

    # 6. Drop the empty static-destructor registration.
    block = "            register_static_destructor(|| {\n                });\n"
    if text.count(block) != 1:
        raise SystemExit("patch_tcpip_td: register_static_destructor block not found once")
    text = text.replace(block, "", 1)

    # 7. Init-globals must not move the non-Copy Winsock.
    sub(r"\*Winsock_45_get\(\);", "let _ = Winsock_45_get();", "Winsock init touch", 1)

    Path(sys.argv[2]).write_text(text)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
