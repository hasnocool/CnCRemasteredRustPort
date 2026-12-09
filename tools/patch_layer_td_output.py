#!/usr/bin/env python3
"""Apply the closure-specific fixes the Tiberian Dawn ``LayerClass``
translation needs.

``TIBERIANDAWN/LAYER.CPP`` is the Tiberian Dawn layer list. Measured: 42 own
live lines. Its live bodies are ``Submit``, ``Sort`` and ``Sorted_Add``; the two
``*Class`` names it reaches are ``LayerClass`` (the module) and ``ObjectClass``
(the element type the base vector stores). The base,
``DynamicVectorClass<ObjectClass *>``, is supplied by ``layerstub.h`` with the
shipped ``VectorClass``/``DynamicVectorClass`` storage surface flattened to the
closure the unit actually reaches.

**The shipped values are the whole risk.** ``Submit`` grows unsorted or delegates
to ``Sorted_Add``; ``Sort`` is one insertion pass comparing
``*(*this)[index+1] < *(*this)[index]``; ``Sorted_Add`` grows by
``Length() + GrowthStep``, scans with ``operator >``, shifts the tail right and
appends. A carried-over vector value -- a different ``GrowthStep`` (10), a
different initial state, a different capacity -- would still compile, so every
one is asserted here before any rewrite, and the differential harness pins the
state on both sides.

What the translation still needs:

1. **The base construction.** cpp2rust emits no ``LayerClass`` constructor (the
   shipped class has none); ``LayerClass::construct`` is spelled to call the
   flattened ``DynamicVectorClass`` constructor with the shipped default size
   of 0.
2. **The flattened layout.** The normaliser copies the base fields into
   ``LayerClass``; the fields are published so the safe wrapper can read
   ``ActiveCount``/``VectorMax``, and the derive is narrowed to ``Copy, Clone``
   with a manual ``Default`` that runs the constructor (an array of raw
   pointers has no derived ``Default``).
3. **The qualified base calls.** The raw translation passes a ``*mut
   LayerClass`` where a ``*mut/*const DynamicVectorClass`` is expected, and
   spells ``DynamicVectorClass::Clear(self as *mut LayerClass)`` inside
   ``Init``. They are rebound over the identical flattened layout.
4. **The members the harness calls.** ``Init``/``One_Time`` are published.

Usage: patch_layer_td_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path

STRUCT_OLD = """#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct LayerClass {
    Vector: [*mut ObjectClass; 256],
    VectorMax: u32,
    IsAllocated: u32,
    ActiveCount: i32,
    GrowthStep: i32,
}
impl LayerClass {
"""

STRUCT_NEW = """#[repr(C)]
#[derive(Copy, Clone)]
pub struct LayerClass {
    pub Vector: [*mut ObjectClass; 256],
    pub VectorMax: u32,
    pub IsAllocated: u32,
    pub ActiveCount: i32,
    pub GrowthStep: i32,
}

impl Default for LayerClass {
    fn default() -> Self {
        unsafe {
            let mut value: LayerClass = std::mem::zeroed();
            LayerClass::construct(&mut value, 0);
            value
        }
    }
}

impl LayerClass {
    /// The implicit shipped constructor: the flattened `DynamicVectorClass`
    /// constructor with its default size of 0 (`VECTOR.CPP:398-403`).
    pub unsafe fn construct(this: *mut Self, mut size: u32) {
        DynamicVectorClass::construct(this as *mut DynamicVectorClass, size);
    }
"""

CALLS = (
    ("DynamicVectorClass::Count(this)",
     "DynamicVectorClass::Count(this as *const DynamicVectorClass)", 1),
    ("DynamicVectorClass::Length(this)",
     "DynamicVectorClass::Length(this as *const DynamicVectorClass)", 2),
    ("DynamicVectorClass::Add(this,",
     "DynamicVectorClass::Add(this as *mut DynamicVectorClass,", 1),
    ("DynamicVectorClass::Resize(this,",
     "DynamicVectorClass::Resize(this as *mut DynamicVectorClass,", 2),
    ("DynamicVectorClass::Clear((self as *mut LayerClass))",
     "DynamicVectorClass::Clear((self as *mut LayerClass as *mut DynamicVectorClass))", 1),
)


BASE_INDEX = re.compile(
    r"(DynamicVectorClass::operator_index_2\(\s*)&raw mut \(\*this\)")


def assert_shape(text: str) -> None:
    if text.count(STRUCT_OLD) != 1:
        raise SystemExit(
            "patch_layer_td_output: the flattened LayerClass shape changed")
    for field in ("Vector", "VectorMax", "IsAllocated", "ActiveCount", "GrowthStep"):
        if text.count("\n    %s:" % field) < 1:
            raise SystemExit(
                "patch_layer_td_output: the field `%s` is missing from the layout"
                % field)
    if text.count("pub unsafe fn Submit(") != 1:
        raise SystemExit("patch_layer_td_output: Submit is missing or duplicated")
    if text.count("pub unsafe fn Sort(") != 1:
        raise SystemExit("patch_layer_td_output: Sort is missing or duplicated")
    if text.count("pub unsafe fn Sorted_Add(") != 1:
        raise SystemExit("patch_layer_td_output: Sorted_Add is missing or duplicated")
    if text.count("unsafe fn Init(&mut self)") != 1:
        raise SystemExit("patch_layer_td_output: Init is missing or duplicated")
    if text.count("unsafe fn One_Time(&mut self)") != 1:
        raise SystemExit("patch_layer_td_output: One_Time is missing or duplicated")

    for needle, why in (
            ("pub unsafe fn operator_lt(", "the ObjectClass '<' operator is missing"),
            ("pub unsafe fn operator_gt(", "the ObjectClass '>' operator is missing"),
            ("pub unsafe fn Sort_Y(", "the de-virtualised Sort_Y key is missing"),
            ("pub SortY: u32,", "the Sort_Y key is not the pinned u32"),
            ("anon_0_LAYER_VECTOR_CAPACITY: anon_0 = 256",
             "the vector capacity is not the stub's pinned 256"),
            ("(*this).GrowthStep = 10;",
             "the constructor's GrowthStep is not the shipped 10"),
            ("if (((*this).IsAllocated != 0) || (!((*this).VectorMax != 0)))",
             "the growth guard is not the shipped (IsAllocated || !VectorMax)"),
            ("(*this).ActiveCount.postfix_inc();",
             "Sorted_Add does not append with the postfix increment")):
        if needle not in text:
            raise SystemExit("patch_layer_td_output: " + why)

    if len(BASE_INDEX.findall(text)) != 11:
        raise SystemExit(
            "patch_layer_td_output: the %d base element calls changed shape"
            % len(BASE_INDEX.findall(text)))

    for old, new, count in CALLS:
        found = text.count(old)
        if found != count:
            raise SystemExit(
                "patch_layer_td_output: `%s` changed shape (%d, expected %d)"
                % (old, found, count))

    if "libc::" in text or "LazyCell" in text or "libcc2rs" in text:
        raise SystemExit(
            "patch_layer_td_output: a libc or shim access survived the translation")


def main() -> int:
    if len(sys.argv) != 3:
        print(__doc__)
        return 2
    src, dest = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()

    assert_shape(text)

    text = text.replace(STRUCT_OLD, STRUCT_NEW)
    text = BASE_INDEX.sub(
        r"\1&raw mut *(this as *mut DynamicVectorClass)", text)
    for old, new, _count in CALLS:
        text = text.replace(old, new)
    text = text.replace("unsafe fn Init(&mut self)", "pub unsafe fn Init(&mut self)")
    text = text.replace(
        "unsafe fn One_Time(&mut self)", "pub unsafe fn One_Time(&mut self)")

    if BASE_INDEX.search(text):
        raise SystemExit("patch_layer_td_output: an uncast base element call survived")
    if "DynamicVectorClass::Count(this)" in text:
        raise SystemExit("patch_layer_td_output: an uncast base call survived")
    if "self as *mut LayerClass))" in text.replace(
            "self as *mut LayerClass as *mut DynamicVectorClass", ""):
        raise SystemExit("patch_layer_td_output: a recursive base call survived")

    for needle, why in (
            ("pub unsafe fn construct(this: *mut Self, mut size: u32)",
             "the LayerClass constructor is missing"),
            ("DynamicVectorClass::construct(this as *mut DynamicVectorClass, size);",
             "the base constructor call is missing"),
            ("DynamicVectorClass::Add(this as *mut DynamicVectorClass,",
             "the Submit base call is missing"),
            ("DynamicVectorClass::Resize(this as *mut DynamicVectorClass,",
             "the growth base call is missing"),
            ("DynamicVectorClass::operator_index_2(&raw mut *(this as *mut DynamicVectorClass)",
             "the element base call is missing"),
            ("pub unsafe fn Init(&mut self)", "the published Init is missing"),
            ("pub unsafe fn One_Time(&mut self)", "the published One_Time is missing")):
        if needle not in text:
            raise SystemExit("patch_layer_td_output: " + why)

    depth = text.count("{") - text.count("}")
    if depth != 0:
        raise SystemExit("patch_layer_td_output: braces unbalanced by %d" % depth)

    dest.write_text(text)
    print("patch_layer_td_output: %d bytes written to %s" % (len(text), dest))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
