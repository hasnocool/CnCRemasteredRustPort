#!/usr/bin/env python3
"""Apply the closure-specific fixes the TD ``IPXAddressClass`` translation needs.

``TIBERIANDAWN/IPXADDR.CPP`` measured **127 own live lines**, class set
``['IPXAddressClass']``. cpp2rust translates the whole class cleanly; two things
still have to be put back:

1. **The default constructor.** cpp2rust lowers ``IPXAddressClass(void)`` into
   ``DefaultConstructibleUnsafe::default_constructor``, and the normaliser drops
   that trait's impls. The shipped body (``IPXADDR.CPP:65-78``) is not a
   formality: it fills all ten address bytes with ``0xff``, i.e. it builds the
   broadcast address. The emitted ``Default`` impl instead hands back
   ``std::mem::zeroed()``, which is the *all-zero* address -- a different
   address entirely. The body is restored as ``construct_0`` and ``Default`` is
   rewired to call it.

2. **Nothing else.** The overload set, the ``WINSOCK_IPX`` dead branch's live
   alternative (`if (header) ... else memset(...,1,...)`) and all six
   comparison operators come out of the translator as the shipped source reads;
   the patch asserts that shape rather than rewriting it.

The patch asserts on every step, so a re-translation whose shape changed fails
loudly.

Usage: patch_ipxaddr_td_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path

MEMBERS = (
    "construct_2",
    "construct_1",
    "operator_eq",
    "operator_ne",
    "operator_gt",
    "operator_lt",
    "operator_ge",
    "operator_le",
    "Set_Address_4",
    "Set_Address_5",
    "Get_Address_6",
    "Get_Address_7",
    "Is_Broadcast",
)

# The shipped default constructor: every byte 0xff (`IPXADDR.CPP:76-85`).
RESTORED_CTOR = """pub unsafe fn construct_0(this: *mut Self) {
        (*this).NetworkNumber = [0xff; 4];
        (*this).NodeAddress = [0xff; 6];
    }
"""

DEFAULT_IMPL = """impl Default for IPXAddressClass {
    fn default() -> Self {
        unsafe {
            let mut __v: IPXAddressClass = std::mem::zeroed();
            IPXAddressClass::construct_0(&raw mut __v);
            __v
        }
    }
}
"""


def replace_default_impl(text: str) -> str:
    """Rewire `Default` from `zeroed()` to the shipped broadcast constructor."""
    anchor = "impl Default for IPXAddressClass {"
    start = text.find(anchor)
    if start == -1:
        raise SystemExit("patch_ipxaddr_td_output: the Default impl is gone")
    if text.find(anchor, start + 1) != -1:
        raise SystemExit("patch_ipxaddr_td_output: two Default impls")
    depth = 0
    end = -1
    for i in range(text.index("{", start), len(text)):
        if text[i] == "{":
            depth += 1
        elif text[i] == "}":
            depth -= 1
            if depth == 0:
                end = i + 1
                break
    if end == -1:
        raise SystemExit("patch_ipxaddr_td_output: unbalanced Default impl")
    while end < len(text) and text[end] == "\n":
        end += 1
    return text[:start] + DEFAULT_IMPL + text[end:]


def restore_default_ctor(text: str) -> str:
    if "pub unsafe fn construct_0(this: *mut Self)" in text:
        raise SystemExit("patch_ipxaddr_td_output: construct_0 already present")
    anchor = "impl IPXAddressClass {\npub unsafe fn construct_2("
    if anchor not in text:
        raise SystemExit("patch_ipxaddr_td_output: construct_2 not found to anchor the ctor")
    return text.replace(
        anchor, "impl IPXAddressClass {\n" + RESTORED_CTOR + "pub unsafe fn construct_2(", 1)


def main() -> int:
    if len(sys.argv) != 3:
        print(__doc__)
        return 2
    src, dest = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()

    if "pub struct IPXAddressClass" not in text:
        raise SystemExit("patch_ipxaddr_td_output: the class is gone")
    for field in ("NetworkNumber: [u8; 4],", "NodeAddress: [u8; 6],"):
        if field not in text:
            raise SystemExit("patch_ipxaddr_td_output: the class lost `%s`" % field)
    for member in MEMBERS:
        if text.count("fn %s(this: *mut Self" % member) != 1:
            raise SystemExit(
                "patch_ipxaddr_td_output: expected one %s, found %d"
                % (member, text.count("fn %s(this: *mut Self" % member)))

    if "pub unsafe fn Is_Broadcast(this: *mut Self) -> bool" not in text:
        raise SystemExit(
            "patch_ipxaddr_td_output: Is_Broadcast is not the TD bool form")

    text = restore_default_ctor(text)
    text = replace_default_impl(text)

    # The restored constructor is the shipped broadcast address, and the
    # translated live branch of Set_Address(header*) is the memset(1) else.
    if "(*this).NetworkNumber = [0xff; 4];" not in text:
        raise SystemExit("patch_ipxaddr_td_output: the restored ctor is not 0xff")
    if text.count("*byte_0.offset(offset as isize) = 1 as u8;") != 2:
        raise SystemExit(
            "patch_ipxaddr_td_output: the memset(...,1,...) branch did not survive")
    if text.count("copy_nonoverlapping") != 12:
        raise SystemExit(
            "patch_ipxaddr_td_output: expected 12 memcpy expansions, found %d"
            % text.count("copy_nonoverlapping"))
    # operator== / operator!= lower three memcmp sites each (the two
    # network-number tests share the node compare), and the four relational
    # operators one each: 3 + 3 + 4.
    if text.count("let mut diff = 0_i32;") != 10:
        raise SystemExit(
            "patch_ipxaddr_td_output: expected 10 memcmp expansions, found %d"
            % text.count("let mut diff = 0_i32;"))

    for bad in ("libc::", "libcc2rs::", "extern crate", "LazyCell",
                "PacketTransport", "ProtocolEnum", "memcpy", "memset", "memcmp"):
        if bad in text:
            raise SystemExit("patch_ipxaddr_td_output: %s survived" % bad)

    if text.count("{") != text.count("}"):
        raise SystemExit("patch_ipxaddr_td_output: braces are unbalanced")

    dest.write_text(text)
    print("patch_ipxaddr_td_output: construct_0 restored (all bytes 0xff), Default "
          "rewired; 12 memcpy + 10 memcmp + 2 memset expansions asserted -> %s"
          % dest)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
