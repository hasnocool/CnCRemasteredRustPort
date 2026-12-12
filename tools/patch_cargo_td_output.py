#!/usr/bin/env python3
"""Apply the closure-specific fixes the `CargoClass` translation needs.

``TIBERIANDAWN/CARGO.CPP`` is 39 own live lines: ``Attach``, ``Detach_Object``
and ``Attached_Object``. It includes ``function.h``; the extraction routes the
umbrella at ``cargo.h`` and supplies ``cargostub.h``, whose closure is exactly
the two members the unit reaches -- ``ObjectClass::Next`` and
``FootClass::Limbo``.

cpp2rust cannot spell concrete inheritance, so the raw translation emits
``FootClass`` without the base's ``Next`` field, and assigns a ``FootClass *``
into an ``ObjectClass *`` slot without the upcast C++ performs implicitly.
This pass asserts the shipped shape before it rewrites anything, then:

1. **Flattens ``ObjectClass`` into ``FootClass``.** The base's ``Next`` becomes
   the first field, which is what ``(*object).Next`` reads and what ``Attach``
   walks. The ``ObjectClass`` type stays for the casts the unit spells.
2. **Restores the two implicit upcasts.** ``o->Next = CargoHold`` and
   ``object->Next = CargoHold`` assign a ``FootClass *`` to an
   ``ObjectClass *``; the shipped C++ upcasts, so the translation casts to
   ``*mut ObjectClass``.
3. **Publishes the two members** so the Rust API and the differential harness
   can read ``Quantity``/``CargoHold`` without a second spelling.
4. **Restores the shipped default constructor.** ``CargoClass(void)`` is inline
   in the header and zeroes both members; the normaliser drops the generated
   trait implementation, so the bare ``Default`` body is replaced with a call
   to an explicit ``construct`` that writes the two shipped values.
5. **Pins the widths** the unit's arithmetic rests on: ``Quantity`` is the
   header's ``unsigned char`` and the hold is a pointer.

Usage: patch_cargo_td_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path

# The shipped `CargoClass` members, in declaration order, with their widths.
FIELDS = (("Quantity", "u8"), ("CargoHold", "*mut FootClass"))

# The stub's `FootClass` recorder fields, which follow the flattened `Next`.
RECORDER = (("Id", "i32"), ("LimboCalls", "i32"))

CONSTRUCT = '''impl CargoClass {
    /// The shipped inline constructor: `{Quantity = 0; CargoHold = 0;}`.
    pub unsafe fn construct(this: *mut Self) {
        (&raw mut (*this).Quantity).write(0_u8);
        (&raw mut (*this).CargoHold).write(std::ptr::null_mut());
    }
}
'''


def struct_body(text: str, name: str) -> str:
    marker = "pub struct %s {" % name
    if marker not in text:
        raise SystemExit("patch_cargo_td_output: the %s type is missing" % name)
    i = text.index(marker)
    j = text.index("\n}\n", i)
    return text[i:j]


def fields(body: str) -> list[tuple[str, str]]:
    return re.findall(r"\n\s*(?:pub )?(\w+): ([^,]+),", body)


def assert_shape(text: str) -> None:
    """The shipped members and bodies, before any rewrite."""
    object_class = fields(struct_body(text, "ObjectClass"))
    if object_class != [("Next", "*mut ObjectClass")]:
        raise SystemExit(
            "patch_cargo_td_output: ObjectClass is %r, the shipped base is one "
            "Next pointer" % (object_class,))

    foot = fields(struct_body(text, "FootClass"))
    if foot != [("Next", "*mut ObjectClass")] + list(RECORDER):
        raise SystemExit(
            "patch_cargo_td_output: FootClass is %r, expected the base's "
            "Next (hoisted by normalize --hierarchy) then the recorder" % (foot,))

    cargo = fields(struct_body(text, "CargoClass"))
    if cargo != list(FIELDS):
        raise SystemExit(
            "patch_cargo_td_output: CargoClass is %r, the shipped members are "
            "%r" % (cargo, list(FIELDS)))

    for name in ("AI", "How_Many", "Is_Something_Attached", "Attach",
                 "Detach_Object", "Attached_Object"):
        count = len(re.findall(r"\bpub unsafe fn %s\(" % name, text))
        if count != 1:
            raise SystemExit(
                "patch_cargo_td_output: %s appears %d times, the shipped "
                "header has one" % (name, count))

    if "pub unsafe fn Attach(this: *mut Self, mut object: *mut FootClass)" \
            not in text:
        raise SystemExit("patch_cargo_td_output: Attach's signature changed")
    if "pub unsafe fn Detach_Object(this: *mut Self) -> *mut FootClass" \
            not in text:
        raise SystemExit("patch_cargo_td_output: Detach_Object changed")
    if "pub unsafe fn Attached_Object(this: *const Self) -> *mut FootClass" \
            not in text:
        raise SystemExit("patch_cargo_td_output: Attached_Object changed")

    # The three bodies, as the shipped unit spells them.
    for needle in (
        "FootClass::Limbo(&raw mut (*object))",
        "let mut o: *mut ObjectClass = (*object).Next;",
        "o = (*o).Next;",
        "(*this).CargoHold = object;",
        "(*this).Quantity = 0_u8;",
        "object = ((*object).Next as *mut FootClass);",
        "(*this).CargoHold = ((*unit).Next as *mut FootClass);",
        "(*unit).Next = std::ptr::null_mut();",
        "(*this).Quantity.postfix_dec();",
    ):
        if needle not in text:
            raise SystemExit(
                "patch_cargo_td_output: the shipped statement %r did not "
                "survive" % needle)

    # The two assignments `CargoClass::Attach` makes through the base pointer.
    for needle in (
        "(*o).Next = (*this).CargoHold;",
        "(*object).Next = (*this).CargoHold;",
    ):
        if needle not in text:
            raise SystemExit(
                "patch_cargo_td_output: the upcast site %r is missing"
                % needle)

def tidy_footclass(text: str) -> str:
    """Drop the blank line the normaliser's hoist leaves after `Next`."""
    old = "    pub Next: *mut ObjectClass,\n\n    pub Id: i32,"
    if old not in text:
        raise SystemExit(
            "patch_cargo_td_output: the hoisted Next/Id shape changed")
    return text.replace(
        old, "    pub Next: *mut ObjectClass,\n    pub Id: i32,", 1)




def restore_upcasts(text: str) -> str:
    """C++ implicitly converts `FootClass *` to `ObjectClass *`; spell it."""
    text = text.replace("(*o).Next = (*this).CargoHold;",
                        "(*o).Next = (*this).CargoHold as *mut ObjectClass;")
    return text.replace("(*object).Next = (*this).CargoHold;",
                        "(*object).Next = (*this).CargoHold as *mut ObjectClass;")


def publish_fields(text: str) -> str:
    body = struct_body(text, "CargoClass")
    fixed = re.sub(r"\n(\s+)(Quantity: u8,)",
                   r"\n\1pub \2", body)
    fixed = re.sub(r"\n(\s+)(CargoHold: \*mut FootClass,)",
                   r"\n\1pub \2", fixed)
    return text.replace(body, fixed, 1)


def restore_constructor(text: str) -> str:
    """The inline constructor the normaliser reduced to a bare zero."""
    if "pub unsafe fn construct(this: *mut Self)" in text:
        return text
    marker = "impl CargoClass {\npub unsafe fn AI"
    if marker not in text:
        raise SystemExit(
            "patch_cargo_td_output: the CargoClass impl is missing")
    text = text.replace(marker, CONSTRUCT + marker, 1)
    old = ("impl Default for CargoClass {\n"
           "    fn default() -> Self {\n"
           "        unsafe {\n"
           "            {\n"
           "                let mut __v: CargoClass = std::mem::zeroed();\n"
           "\n"
           "                __v\n"
           "            }\n"
           "        }\n"
           "    }\n"
           "}")
    new = ("impl Default for CargoClass {\n"
           "    fn default() -> Self {\n"
           "        unsafe {\n"
           "            let mut __v: CargoClass = std::mem::zeroed();\n"
           "            CargoClass::construct(&raw mut __v);\n"
           "            __v\n"
           "        }\n"
           "    }\n"
           "}")
    if old not in text:
        raise SystemExit(
            "patch_cargo_td_output: the generated Default body changed")
    return text.replace(old, new, 1)


def assert_widths(text: str) -> None:
    body = struct_body(text, "CargoClass")
    if fields(body) != list(FIELDS):
        raise SystemExit(
            "patch_cargo_td_output: the published members are not the shipped "
            "ones")
    foot = struct_body(text, "FootClass")
    got = fields(foot)
    if got[:1] != [("Next", "*mut ObjectClass")] or got[1:] != list(RECORDER):
        raise SystemExit(
            "patch_cargo_td_output: the flattened FootClass is %r" % (got,))


def main() -> int:
    if len(sys.argv) != 3:
        print("usage: patch_cargo_td_output.py IN.rs OUT.rs", file=sys.stderr)
        return 2
    text = Path(sys.argv[1]).read_text()
    assert_shape(text)
    text = tidy_footclass(text)
    text = restore_upcasts(text)
    text = publish_fields(text)
    text = restore_constructor(text)
    assert_widths(text)
    Path(sys.argv[2]).write_text(text)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
