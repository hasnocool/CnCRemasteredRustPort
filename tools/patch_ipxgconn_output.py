#!/usr/bin/env python3
"""Apply the closure-specific fixes the `ipxgconn` translation needs.

`REDALERT/IPXGCONN.CPP` is `IPXGlobalConnClass`, translated against
`ipxgconnstub.h`: the `IPXAddressClass` value type, the reduced
`CommBufferClass`/`ConnectionClass` chain (Red Alert's `IPXConnClass` derives
from `ConnectionClass` directly), the two `TcpipManagerClass` members, and the
IPX runtime -- all de-virtualised and inline. This patch supplies what that
shape still needs:

1. **The base-class prefixes.** cpp2rust lowers a base with data members by
   dropping the fields and the base constructor call, leaving every inherited
   member access unresolved. The fields are inserted in declaration order and
   each constructor chains to its base, exactly as the C++ object model lays
   them out.
2. **The default `IPXAddressClass` constructor.** The normaliser drops the
   lowered default constructor, and `IPXADDR.CPP`'s is not empty: it builds
   the broadcast address, which `Send_Packet`'s no-address extra buffer and the
   base constructor's `!Address.Is_Broadcast()` branch read. The shipped body
   is restored as `construct_0` and called at every default-construction site.
3. **The base `Init` receiver cast.** `IPXConnClass::Init` calls the qualified
   `ConnectionClass::Init(this)`, whose receiver is a different type here.
4. **The `Winsock` global.** It is declared `extern` and carries no state; the
   module only calls its two members, so the translation defines an empty
   static and routes the generated receiver at it.
5. **The stub ABI names.** cpp2rust suffixes the extern declarations with
   overload indices (`cnc_ipxgconn_open_socket_3`, ...); the calls are routed
   at the crate's `#[no_mangle]` symbols, which are the same ones the C++
   extraction links.
6. **`Send` and `Service_Receive_Queue` published**, because the wrapper
   exposes the shipped protected members for the differential harness.

Usage: patch_ipxgconn_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path

EXTERN_RENAMES = {
    "cnc_ipxgconn_open_socket_3": "cnc_ipxgconn_open_socket",
    "cnc_ipxgconn_close_socket_5": "cnc_ipxgconn_close_socket",
    "cnc_ipxgconn_get_local_target_7": "cnc_ipxgconn_get_local_target",
    "cnc_ipxgconn_start_listening_9": "cnc_ipxgconn_start_listening",
    "cnc_ipxgconn_shut_down_11": "cnc_ipxgconn_shut_down",
    "cnc_ipxgconn_send_packet_13": "cnc_ipxgconn_send_packet",
    "cnc_ipxgconn_broadcast_packet_15": "cnc_ipxgconn_broadcast_packet",
    "cnc_ipxgconn_winsock_connected_16": "cnc_ipxgconn_winsock_connected",
    "cnc_ipxgconn_winsock_write_17": "cnc_ipxgconn_winsock_write",
}

WINSOCK_RECEIVER = "&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Winsock_18))"

CONNECTION_FIELDS = """    pub Queue: *mut CommBufferClass,
    pub MaxPacketLen: i32,
    pub PacketBuf: *mut c_char,
    pub MagicNum: u16,
    pub RetryDelta: u32,
    pub MaxRetries: u32,
    pub Timeout: u32,
    pub NumRecNoAck: u32,
    pub NumRecAck: u32,
    pub NumSendNoAck: u32,
    pub NumSendAck: u32,
    pub LastSeqID: u32,
    pub LastReadID: u32,
"""

IPXCONN_FIELDS = """    pub Address: IPXAddressClass,
    pub ImmediateAddress: [u8; 6],
    pub Immed_Set: i32,
    pub ID: i32,
    pub Name: [c_char; 40],
"""

DEFAULT_CTOR = '''    /// `IPXADDR.CPP:77-92`: the shipped default constructor builds the
    /// broadcast address. The normaliser drops the lowered default
    /// constructor, and this one is not empty -- the base constructor's
    /// `!Address.Is_Broadcast()` branch and `Send_Packet`'s no-address extra
    /// buffer read it. The body is restored here.
    pub unsafe fn construct_0(this: *mut Self) {
        (*this).NetworkNumber = [0xff_u8; 4];
        (*this).NodeAddress = [0xff_u8; 6];
    }
'''

WINSOCK_STATIC = '''
/// `TCPIP.H:177`'s global connection manager. The module only calls its two
/// members and the class carries no state, so the translation forms it here;
/// the C++ extraction's `ipxgconnstub.cpp` supplies the same empty object.
#[allow(non_upper_case_globals)]
pub static mut WINSOCK: TcpipManagerClass = TcpipManagerClass {};
'''


def insert_after(text: str, anchor: str, addition: str) -> str:
    if anchor not in text:
        raise SystemExit("patch_ipxgconn_output: %r is missing" % anchor)
    return text.replace(anchor, anchor + addition, 1)


def assert_shape(text: str) -> None:
    for marker in ("pub struct IPXGlobalConnClass {",
                   "pub struct IPXConnClass {",
                   "pub struct ConnectionClass {",
                   "pub struct CommBufferClass {",
                   "pub struct IPXAddressClass {",
                   "impl IPXAddressClass {",
                   "impl IPXGlobalConnClass {",
                   "impl IPXConnClass {",
                   "impl ConnectionClass {",
                   "impl TcpipManagerClass {"):
        if marker not in text:
            raise SystemExit("patch_ipxgconn_output: %r is missing" % marker)
    for method in ("fn Send_Packet(", "fn Receive_Packet(", "fn Get_Packet(",
                   "fn Set_Bridge(", "fn Send(", "fn Service_Receive_Queue("):
        if method not in text:
            raise SystemExit("patch_ipxgconn_output: %s did not survive" % method)
    for field in ("pub ProductID: u16,", "pub BridgeNet: [u8; 4],",
                  "pub BridgeNode: [u8; 6],", "pub IsBridge: i32,",
                  "LastAddress: [IPXAddressClass; 4],",
                  "LastPacketID: [u32; 4],", "LastRXIndex: i32,"):
        if field not in text:
            raise SystemExit("patch_ipxgconn_output: %r is missing" % field)


def route_externs(text: str) -> str:
    for old, new in EXTERN_RENAMES.items():
        if old not in text:
            raise SystemExit(
                "patch_ipxgconn_output: the stub call shape `%s` is missing" % old)
        text = text.replace(old, "crate::%s" % new)
    if re.search(r"cnc_ipxgconn_[a-z_]+_\d+", text):
        raise SystemExit("patch_ipxgconn_output: a suffixed stub call survived")
    return text


def route_winsock(text: str) -> str:
    count = text.count(WINSOCK_RECEIVER)
    if count == 0:
        raise SystemExit("patch_ipxgconn_output: the Winsock receiver is missing")
    text = text.replace(WINSOCK_RECEIVER, "&raw mut WINSOCK")
    if "Winsock_18" in text:
        raise SystemExit("patch_ipxgconn_output: an unresolved Winsock survived")
    return text


def flatten_bases(text: str) -> str:
    text = insert_after(text, "pub struct IPXConnClass {\n", CONNECTION_FIELDS)
    text = insert_after(text, "pub struct IPXGlobalConnClass {\n",
                        CONNECTION_FIELDS + IPXCONN_FIELDS)

    anchor = "        (&raw mut (*this).ImmediateAddress).write(<[u8; 6]>::default());\n"
    text = text.replace(
        anchor,
        "        ConnectionClass::construct(this as *mut ConnectionClass, numsend,\n"
        "                                   numreceive, maxlen, magicnum, 2,\n"
        "                                   4294967295, 60, extralen);\n"
        "        IPXAddressClass::construct_0(&raw mut (*this).Address);\n" + anchor, 1)

    anchor = "        (&raw mut (*this).ProductID).write(0_u16);\n"
    text = text.replace(
        anchor,
        "        IPXConnClass::construct(\n"
        "            this as *mut IPXConnClass, numsend, numreceive,\n"
        "            maxlen + (std::mem::size_of::<GlobalHeaderType>() as i32)\n"
        "                - (std::mem::size_of::<CommHeaderType>() as i32),\n"
        "            4661, std::ptr::null_mut(), 0, (c\"\".as_ptr()).cast_mut(),\n"
        "            std::mem::size_of::<IPXAddressClass>() as i32);\n" + anchor, 1)

    for marker in ("ConnectionClass::construct(this as *mut ConnectionClass",
                   "IPXConnClass::construct(\n            this as *mut IPXConnClass"):
        if marker not in text:
            raise SystemExit("patch_ipxgconn_output: the base chain is missing")
    return text


def add_default_ctor(text: str) -> str:
    marker = "impl IPXAddressClass {\n"
    if "fn construct_0(" in text:
        raise SystemExit("patch_ipxgconn_output: construct_0 already exists")
    text = insert_after(text, marker, DEFAULT_CTOR)

    pattern = re.compile(
        r"(?P<indent>[ ]*)let mut __v: IPXAddressClass = std::mem::zeroed\(\);\n"
        r"[ ]*\n"
        r"(?P=indent)__v\n")
    text, count = pattern.subn(
        lambda m: (m.group("indent")
                   + "let mut __v: IPXAddressClass = std::mem::zeroed();\n"
                   + m.group("indent")
                   + "IPXAddressClass::construct_0(&raw mut __v);\n"
                   + m.group("indent") + "__v\n"),
        text)
    if count != 2:
        raise SystemExit(
            "patch_ipxgconn_output: expected two default-address sites, found %d"
            % count)

    old = "        let mut dest_addr: IPXAddressClass = std::mem::zeroed();\n"
    if text.count(old) != 1:
        raise SystemExit(
            "patch_ipxgconn_output: expected one dest_addr site, found %d"
            % text.count(old))
    text = text.replace(
        old,
        "        let mut dest_addr: IPXAddressClass = std::mem::zeroed();\n"
        "        IPXAddressClass::construct_0(&raw mut dest_addr);\n")
    return text


def cast_base_receiver(text: str) -> str:
    old = "ConnectionClass::Init(this)"
    if old not in text:
        raise SystemExit("patch_ipxgconn_output: the base Init call is missing")
    text = text.replace(old, "ConnectionClass::Init(this as *mut ConnectionClass)")
    return text


def publish_members(text: str) -> str:
    old = "unsafe fn Send(\n        this: *mut Self,"
    if text.count(old) != 2:
        raise SystemExit(
            "patch_ipxgconn_output: expected the base and global Send, found %d"
            % text.count(old))
    text = text.replace(old, "pub unsafe fn Send(\n        this: *mut Self,")
    old = "unsafe fn Service_Receive_Queue(this: *mut Self) -> i32 {"
    if old not in text:
        raise SystemExit("patch_ipxgconn_output: the Service_Receive_Queue is missing")
    text = text.replace(old, "pub unsafe fn Service_Receive_Queue(this: *mut Self) -> i32 {")
    return text


def add_winsock_static(text: str) -> str:
    if "pub static mut WINSOCK" in text:
        raise SystemExit("patch_ipxgconn_output: WINSOCK already exists")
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
    text = flatten_bases(text)
    text = add_default_ctor(text)
    text = cast_base_receiver(text)
    text = publish_members(text)
    text = add_winsock_static(text)

    depth = text.count("{") - text.count("}")
    if depth != 0:
        raise SystemExit("patch_ipxgconn_output: braces unbalanced by %d" % depth)
    dest.write_text(text)
    print("patch_ipxgconn_output: %d bytes written to %s" % (len(text), dest))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
