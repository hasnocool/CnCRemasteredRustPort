#!/usr/bin/env python3
"""Apply the closure-specific fixes the `CargoClass` translation needs.

`REDALERT/CARGO.CPP` is 39 own live lines: `Attach`, `Detach_Object` and
`Attached_Object`. The stub flattens the shipped
`ObjectClass -> TechnoClass -> FootClass` chain into one `FootClass` because the
unit reaches only `Next` and `Limbo`; `ObjectClass` and `TechnoClass` are
aliases of the flattened class, so cpp2rust emits the closure without a base to
drop.

This pass asserts the shipped shape before it rewrites anything (both fields
and their widths, all three members, the intrusive-list arithmetic, the
`Quantity = 0` recount and the `postfix_dec` detach), then:

1. **Publishes the two state fields.** `Quantity` is a one-byte
   `unsigned char` and `CargoHold` the list head; cpp2rust leaves both private
   and the wrapper and harness read them.
2. **Publishes the flattened closure's fields** -- `Next`, `LimboCalls` and
   `IsInLimbo` -- which the differential harness observes.
3. **Asserts the packed layout**: `Next` at offset zero (the shipped intrusive
   list's upcasts assume it), `Quantity` at zero and `CargoHold` at the pointer
   alignment of the flat `CargoClass`.

Usage: patch_cargo_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path

# The shipped `CargoClass` fields and their widths. `Quantity` is the shipped
# `unsigned char`; `CargoHold` is a `FootClass *`.
FIELDS = (
    ("Quantity", "u8"),
    ("CargoHold", "*mut FootClass"),
)

# The flattened base's fields: the intrusive `Next` pointer first, then the two
# recorder fields the stub's `Limbo` writes.
FOOT_FIELDS = (
    ("Next", "*mut FootClass"),
    ("LimboCalls", "i32"),
    ("IsInLimbo", "u8"),
)

# The three members the shipped unit owns, with their exact signatures.
MEMBERS = (
    "pub unsafe fn Attach(this: *mut Self, mut object: *mut FootClass)",
    "pub unsafe fn Detach_Object(this: *mut Self) -> *mut FootClass",
    "pub unsafe fn Attached_Object(this: *const Self) -> *mut FootClass",
)

# The shipped arithmetic, read off `CARGO.CPP:84-178`. Every string below is a
# decision the unit makes; if one moves, the patch stops rather than guess.
BODY = (
    "FootClass::Limbo(&raw mut (*object))",
    "let mut o: *mut FootClass = (*object).Next;",
    "if ((*o).Next as *mut c_void).is_null() {",
    "(*o).Next = (*this).CargoHold;",
    "(*this).CargoHold = object;",
    "(*this).Quantity = 0_u8;",
    "(*this).Quantity.postfix_inc();",
    "object = ((*object).Next as *mut FootClass);",
    "(*this).CargoHold = ((*unit).Next as *mut FootClass);",
    "(*unit).Next = std::ptr::null_mut();",
    "(*this).Quantity.postfix_dec();",
    "return (unit as *mut FootClass);",
    "return ((*this).CargoHold);",
    "return std::ptr::null_mut();",
    "CargoClass::Is_Something_Attached(this)",
    "return ((*this).Quantity as i32);",
    "return (!(((*this).CargoHold).is_null()));",
)

LAYOUT = (
    "\n\n/// The flattened layout, asserted. `Next` is the intrusive list's\n"
    "/// pointer at offset zero -- the shipped upcasts and downcasts assume it --\n"
    "/// and `Quantity` counts the hold as the shipped one-byte `unsigned char`.\n"
    "const _: () = {\n"
    "    assert!(std::mem::size_of::<u8>() == 1);\n"
    "    assert!(std::mem::offset_of!(FootClass, Next) == 0);\n"
    "    assert!(std::mem::offset_of!(FootClass, LimboCalls)\n"
    "        == std::mem::size_of::<usize>());\n"
    "    assert!(std::mem::offset_of!(FootClass, IsInLimbo)\n"
    "        == std::mem::size_of::<usize>() + 4);\n"
    "    assert!(std::mem::offset_of!(CargoClass, Quantity) == 0);\n"
    "    assert!(std::mem::offset_of!(CargoClass, CargoHold)\n"
    "        == std::mem::align_of::<usize>());\n"
    "};\n")


def struct_body(text: str, name: str) -> str:
    marker = "pub struct %s {" % name
    if marker not in text:
        raise SystemExit("patch_cargo_output: the %s type is missing" % name)
    i = text.index(marker)
    j = text.index("\n}\n", i)
    return text[i:j]


def assert_shape(text: str) -> None:
    """The shipped members, widths and arithmetic, before any rewrite."""
    body = struct_body(text, "CargoClass")
    seen = re.findall(r"\n\s*(?:pub )?(\w+): ([^,]+),", body)
    if seen != list(FIELDS):
        raise SystemExit(
            "patch_cargo_output: CargoClass fields are %r, the shipped ones "
            "are %r" % (seen, list(FIELDS)))

    foot = struct_body(text, "FootClass")
    foot_seen = re.findall(r"\n\s*(?:pub )?(\w+): ([^,]+),", foot)
    if foot_seen != list(FOOT_FIELDS):
        raise SystemExit(
            "patch_cargo_output: FootClass fields are %r, the flattened "
            "closure is %r" % (foot_seen, list(FOOT_FIELDS)))

    for member in MEMBERS:
        count = text.count(member + " {")
        if count != 1:
            raise SystemExit(
                "patch_cargo_output: %r appears %d times, the shipped unit "
                "has one" % (member, count))

    for wanted in BODY:
        if wanted not in text:
            raise SystemExit(
                "patch_cargo_output: the shipped body lost %r" % wanted)

    # The constructors the header carries: the default one and the NoInit one
    # both zero the two fields. cpp2rust keeps one explicit `construct_1`.
    if "pub unsafe fn construct_1(this: *mut Self, _a0: *const NoInitClass)" \
            not in text:
        raise SystemExit(
            "patch_cargo_output: the constructor signature changed")
    for zeroed in ("(&raw mut (*this).Quantity).write(0_u8);",
                   "(&raw mut (*this).CargoHold).write(std::ptr::null_mut());"):
        if zeroed not in text:
            raise SystemExit(
                "patch_cargo_output: the constructor lost %r" % zeroed)


def publish_fields(text: str) -> str:
    for name, width in FIELDS:
        private = "    %s: %s,\n" % (name, width)
        public = "    pub %s: %s,\n" % (name, width)
        if private in text:
            text = text.replace(private, public, 1)
    for name, width in FOOT_FIELDS:
        private = "    %s: %s,\n" % (name, width)
        public = "    pub %s: %s,\n" % (name, width)
        if private in text:
            text = text.replace(private, public, 1)

    for name, width in FIELDS:
        if "    pub %s: %s,\n" % (name, width) not in text:
            raise SystemExit(
                "patch_cargo_output: %s is still private" % name)
    for name, width in FOOT_FIELDS:
        if "    pub %s: %s,\n" % (name, width) not in text:
            raise SystemExit(
                "patch_cargo_output: FootClass::%s is still private" % name)
    return text


def main() -> int:
    if len(sys.argv) != 3:
        print(__doc__)
        return 2
    src, dest = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()

    assert_shape(text)
    text = publish_fields(text)

    if "offset_of!(CargoClass, CargoHold)" not in text:
        text = text + LAYOUT

    if re.search(r"\blibc::", text):
        raise SystemExit("patch_cargo_output: a libc-qualified name survived")
    if re.search(r"LazyCell", text):
        raise SystemExit("patch_cargo_output: a LazyCell spelling survived")

    depth = text.count("{") - text.count("}")
    if depth != 0:
        raise SystemExit("patch_cargo_output: braces unbalanced by %d" % depth)

    dest.write_text(text)
    print("patch_cargo_output: %d bytes written to %s" % (len(text), dest))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
