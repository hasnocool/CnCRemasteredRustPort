#!/usr/bin/env python3
"""Apply the closure-specific fixes the `ipxconn` translation needs.

`TIBERIANDAWN/IPXCONN.CPP` is `IPXConnClass`, translated against
`ipxconnstub.h`: the `IPXAddressClass` value type, the `NonSequencedConnClass` base
(reduced to constructor and `Init`), the two `TcpipManagerClass` members, and
the IPX runtime -- all de-virtualised and inline. This patch supplies what that
shape still needs:

1. **The default `IPXAddressClass` constructor.** cpp2rust lowers an inline
   default constructor away, and `IPXADDR.CPP`'s is not empty: it builds the
   broadcast address, which is exactly what the derived constructor's
   `!Address.Is_Broadcast()` branch reads when the caller passed no address.
   The shipped body is restored as `construct_0` and called in declaration
   order, before the other members.
2. **The base's receiver cast.** `Init` calls the qualified
   `ConnectionClass::Init(this)`, whose receiver is `*mut IPXConnClass` here.
3. **The `Winsock` global.** It is declared `extern` and carries no state; the
   module only calls its two members, so the translation defines an empty
   static and routes the generated receiver at it.
4. **The stub ABI names.** cpp2rust suffixes the extern declarations with
   overload indices (`cnc_ipxconn_open_socket_2`, ...); the calls are routed at
   the crate's `#[no_mangle]` symbols, which are the same ones the C++
   extraction links.
5. **`Send` published**, because the wrapper exposes the shipped protected
   member for the differential harness.

Usage: patch_ipxconn_td_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path

EXTERN_RENAMES = {
    "cnc_ipxconn_open_socket_2": "cnc_ipxconn_open_socket",
    "cnc_ipxconn_close_socket_4": "cnc_ipxconn_close_socket",
    "cnc_ipxconn_get_local_target_6": "cnc_ipxconn_get_local_target",
    "cnc_ipxconn_start_listening_8": "cnc_ipxconn_start_listening",
    "cnc_ipxconn_shut_down_10": "cnc_ipxconn_shut_down",
    "cnc_ipxconn_send_packet_12": "cnc_ipxconn_send_packet",
    "cnc_ipxconn_broadcast_packet_14": "cnc_ipxconn_broadcast_packet",
        "cnc_ipxconn_winsock_connected_15": "cnc_ipxconn_winsock_connected",
    "cnc_ipxconn_winsock_write_16": "cnc_ipxconn_winsock_write",
}

WINSOCK_RECEIVER = "&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Winsock_17))"

DEFAULT_CTOR = '''    /// `IPXADDR.CPP:83-100`: the shipped default constructor builds the
    /// broadcast address. cpp2rust lowers an inline default constructor away,
    /// and this one is not empty -- the derived constructor's
    /// `!Address.Is_Broadcast()` branch reads it. The body is restored here.
    pub unsafe fn construct_0(this: *mut Self) {
        (*this).NetworkNumber = [0xff_u8; 4];
        (*this).NodeAddress = [0xff_u8; 6];
    }
'''

ADDRESS_INIT = "        IPXAddressClass::construct_0(&raw mut (*this).Address);\n"

WINSOCK_STATIC = '''
/// `TCPIP.H:177`'s global connection manager. The module only calls its two
/// members and the class carries no state, so the translation forms it here;
/// the C++ extraction's `ipxconnstub.cpp` supplies the same empty object.
#[allow(non_upper_case_globals)]
pub static mut WINSOCK: TcpipManagerClass = TcpipManagerClass {};
'''


def assert_shape(text: str) -> None:
    for marker in ("pub struct IPXConnClass {",
                   "pub struct IPXAddressClass {",
                   "impl IPXAddressClass {",
                   "impl IPXConnClass {",
                   "impl NonSequencedConnClass {",
                   "impl TcpipManagerClass {"):
        if marker not in text:
            raise SystemExit("patch_ipxconn_td_output: %r is missing" % marker)
    for method in ("fn Init(", "fn Configure(", "fn Start_Listening(",
                   "fn Stop_Listening(", "fn Send(", "fn Open_Socket(",
                   "fn Close_Socket(", "fn Send_To(", "fn Broadcast("):
        if method not in text:
            raise SystemExit("patch_ipxconn_td_output: %s did not survive" % method)
    for field in ("pub Address: IPXAddressClass,",
                  "pub ImmediateAddress: [u8; 6],",
                  "pub Immed_Set: i32,",
                  "pub ID: i32,",
                  "pub Name: [c_char; 40],"):
        if field not in text:
            raise SystemExit("patch_ipxconn_td_output: %r is missing" % field)
    for static in ("Socket_18", "ConnectionNum_19", "PacketLen_20",
                   "ListenECB_21", "ListenHeader_22", "ListenBuf_23",
                   "SendECB_24", "SendHeader_25", "SendBuf_26",
                   "Handler_27", "Configured_28", "SocketOpen_29",
                   "Listening_30"):
        if "pub static %s:" % static not in text:
            raise SystemExit("patch_ipxconn_td_output: the %s static is missing"
                             % static)


def route_externs(text: str) -> str:
    for old, new in EXTERN_RENAMES.items():
        if old not in text:
            raise SystemExit(
                "patch_ipxconn_td_output: the stub call shape `%s` is missing" % old)
        text = text.replace(old, "crate::%s" % new)
    if re.search(r"cnc_ipxconn_[a-z_]+_\d+", text):
        raise SystemExit("patch_ipxconn_td_output: a suffixed stub call survived")
    return text


def route_winsock(text: str) -> str:
    count = text.count(WINSOCK_RECEIVER)
    if count == 0:
        raise SystemExit("patch_ipxconn_td_output: the Winsock receiver is missing")
    text = text.replace(WINSOCK_RECEIVER, "&raw mut WINSOCK")
    if "Winsock_17" in text:
        raise SystemExit("patch_ipxconn_td_output: an unresolved Winsock survived")
    return text


def add_default_ctor(text: str) -> str:
    marker = "impl IPXAddressClass {\n"
    if marker not in text:
        raise SystemExit("patch_ipxconn_td_output: the IPXAddressClass impl is missing")
    if "fn construct_0(" in text:
        raise SystemExit("patch_ipxconn_td_output: construct_0 already exists")
    text = text.replace(marker, marker + DEFAULT_CTOR, 1)

    anchor = "        (&raw mut (*this).ImmediateAddress).write(<[u8; 6]>::default());\n"
    if anchor not in text:
        raise SystemExit(
            "patch_ipxconn_td_output: the constructor's member-init anchor is missing")
    text = text.replace(anchor, ADDRESS_INIT + anchor, 1)
    if "IPXAddressClass::construct_0(&raw mut (*this).Address)" not in text:
        raise SystemExit("patch_ipxconn_td_output: the address default was not called")
    return text


def cast_base_receiver(text: str) -> str:
    old = "NonSequencedConnClass::Init(this)"
    if old not in text:
        raise SystemExit("patch_ipxconn_td_output: the base Init call is missing")
    text = text.replace(
        old, "NonSequencedConnClass::Init(this as *mut NonSequencedConnClass)")
    return text


def publish_send(text: str) -> str:
    old = "unsafe fn Send(this: *mut Self, mut buf: *mut c_char, mut buflen: i32) -> i32 {"
    if old not in text:
        raise SystemExit("patch_ipxconn_td_output: the Send member is missing")
    text = text.replace(
        old,
        "pub unsafe fn Send(this: *mut Self, mut buf: *mut c_char, mut buflen: i32) -> i32 {")
    old = "unsafe fn Broadcast(mut buf: *mut c_char, mut buflen: i32) -> i32 {"
    if old not in text:
        raise SystemExit("patch_ipxconn_td_output: the Broadcast member is missing")
    text = text.replace(old,
                        "pub unsafe fn Broadcast(mut buf: *mut c_char, mut buflen: i32) -> i32 {")
    return text


def add_winsock_static(text: str) -> str:
    if "pub static mut WINSOCK" in text:
        raise SystemExit("patch_ipxconn_td_output: WINSOCK already exists")
    return text + WINSOCK_STATIC


def main() -> int:
    if len(sys.argv) != 3:
        print(__doc__)
        return 2
    src, dest = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()

    assert_shape(text)
    text = route_externs(text)
    text = route_winsock(text)
    text = add_default_ctor(text)
    text = cast_base_receiver(text)
    text = publish_send(text)
    text = add_winsock_static(text)

    depth = text.count("{") - text.count("}")
    if depth != 0:
        raise SystemExit("patch_ipxconn_td_output: braces unbalanced by %d" % depth)
    dest.write_text(text)
    print("patch_ipxconn_td_output: %d bytes written to %s" % (len(text), dest))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
