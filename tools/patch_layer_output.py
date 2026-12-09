#!/usr/bin/env python3
"""Apply the closure-specific fixes the Red Alert ``LayerClass`` translation
needs.

``REDALERT/LAYER.CPP`` measured: 42 own live lines, whose three live bodies are
``Submit``, ``Sort`` and ``Sorted_Add``. The two ``*Class`` names the unit
reaches are ``LayerClass`` (the module) and ``ObjectClass`` (its elements); the
container between them is the shipped ``DynamicVectorClass<ObjectClass *>``,
flattened onto one concrete class by ``layerstub.h``.

What the normaliser leaves that this patch must finish:

1. **``ObjectClass::Sort_Y``.** The shipped class declares it virtual
   (``OBJECT.H:180``) and the operator bodies call it
   (``OBJECT.H:142-143``). cpp2rust lowers virtual calls to ordinary method
   calls, but the normaliser strips the virtual declaration, so the method the
   two operators call is re-emitted as the shipped ``return(Coord)`` body
   (``OBJECT.CPP:612-619``).

2. **The flattened base on ``LayerClass``.** The normaliser copies the five
   base fields into the ``LayerClass`` struct, but the three live bodies still
   name the base's static functions with a ``*mut LayerClass``. The base's
   layout is a prefix of the derived struct, so a pointer cast is the shipped
   base-pointer conversion; wrappers with the shipped signatures are emitted
   and the bodies rebound onto them.

3. **The allocation pair.** ``new T[size]`` is lowered as
   ``Box::leak(collect::<Box<[*mut ObjectClass]>>())`` -- a **Rust**
   allocation -- and both ``delete[]`` sites as a **libc** free whose count is
   ``malloc_usable_size``. The two do not match; the frees are spelled as the
   ``Box<[ *mut ObjectClass ]>`` whose length is the vector's own
   ``VectorMax`` (the count the allocation was made with), exactly as
   ``patch_buff_output.py`` fixes the same mismatch. The placement-new branch
   (``new((void*)array) T[size]``) is likewise restored to write through the
   caller's array instead of leaking a fresh ``Box``.

The patch asserts on every step, so a re-translation whose shape changed fails
loudly instead of silently reintroducing the mismatch.

Usage: patch_layer_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path

# The two `delete[]` shapes the normaliser leaves, one in `Clear`, one in
# `Resize`. Both count the C heap's rounded-up usable size, which is the wrong
# count for an allocation the Rust allocator made.
DELETE_RE = re.compile(
    r"(?P<indent>[ ]*)\{\n"
    r"[ ]*let mut __p = self\.Vector;\n"
    r"[ ]*if !__p\.is_null\(\) \{\n"
    r"[ ]*::std::mem::drop\(Box::from_raw\(::std::slice::from_raw_parts_mut\(\n"
    r"[ ]*__p,\n"
    r"[ ]*cnc_malloc_usable_size\(__p as \*mut c_void\)\n"
    r"[ ]*/ ::std::mem::size_of::<\*mut ObjectClass>\(\),\n"
    r"[ ]*\)\)\)\n"
    r"[ ]*\}\n"
    r"[ ]*\}"
)

# The placement-new branches. The shipped spelling is
# `new((void*)array) T[size]`, which writes through the caller's buffer; the
# translation ignores `array` and leaks a fresh Box instead.
CONSTRUCT_ARRAY_OLD = """            if !(array).is_null() {
                (*this).Vector = Box::leak(
                    (0..(size as usize))
                        .map(|_| std::ptr::null_mut())
                        .collect::<Box<[*mut ObjectClass]>>(),
                );
            } else {"""

CONSTRUCT_ARRAY_NEW = """            if !(array).is_null() {
                (*this).Vector = array as *mut *mut ObjectClass;
            } else {"""

# The shipped `Resize` spells `if (!array) new T[newsize]; else placement`,
# which the translation keeps as `if (!(!(array).is_null()))`: the allocate
# branch is the `if`, the placement branch is the `else`.
RESIZE_ARRAY_OLD = """            } else {
                newptr = Box::leak(
                    (0..(newsize as usize))
                        .map(|_| std::ptr::null_mut())
                        .collect::<Box<[*mut ObjectClass]>>(),
                );
            }"""

RESIZE_ARRAY_NEW = """            } else {
                newptr = array as *mut *mut ObjectClass;
            }"""

# The base wrappers, emitted once. Their bodies are the shipped base-pointer
# conversion and the shipped signatures of the functions the live bodies call.
WRAPPERS = """impl LayerClass {
    /* The shipped `LayerClass` derives `DynamicVectorClass<ObjectClass *>`; a
    ** `LayerClass *` is a `DynamicVectorClass *` in the shipped layout (the
    ** base is a prefix), so these wrappers are the implicit base conversion
    ** the compiler performed before the base was flattened. */
    pub unsafe fn construct(this: *mut Self, size: u32) {
        DynamicVectorClass::construct(this as *mut DynamicVectorClass, size, std::ptr::null());
    }
    pub unsafe fn Clear(&mut self) {
        DynamicVectorClass::Clear(&mut *(self as *mut LayerClass as *mut DynamicVectorClass));
    }
    unsafe fn Resize(
        &mut self,
        newsize: u32,
        array: *const *mut ObjectClass,
    ) -> i32 {
        DynamicVectorClass::Resize(
            &mut *(self as *mut LayerClass as *mut DynamicVectorClass),
            newsize,
            array,
        )
    }
    pub unsafe fn Add(this: *mut Self, object: *const *mut ObjectClass) -> i32 {
        DynamicVectorClass::Add(this as *mut DynamicVectorClass, object)
    }
    pub unsafe fn Count(this: *const Self) -> i32 {
        DynamicVectorClass::Count(this as *const DynamicVectorClass)
    }
    pub unsafe fn Length(this: *const Self) -> u32 {
        DynamicVectorClass::Length(this as *const DynamicVectorClass)
    }
    pub unsafe fn operator_index_3(this: *mut Self, index: u32) -> *mut *mut ObjectClass {
        DynamicVectorClass::operator_index_3(this as *mut DynamicVectorClass, index)
    }
    /* The element at `index`, for the C ABI: the shipped vector stores
    ** `ObjectClass *`, and this returns that pointer. */
    pub unsafe fn object_at(this: *const Self, index: u32) -> *const ObjectClass {
        *DynamicVectorClass::operator_index_4(this as *const DynamicVectorClass, index)
    }
    /* `VECTOR.H:162`: `Set_Growth_Step(int step) {return(GrowthStep = step);}`. */
    pub unsafe fn Set_Growth_Step(this: *mut Self, step: i32) -> i32 {
        let vec = this as *mut DynamicVectorClass;
        (*vec).GrowthStep = step;
        return (*vec).GrowthStep;
    }
    pub unsafe fn Growth_Step(this: *const Self) -> i32 {
        return (*(this as *const DynamicVectorClass)).GrowthStep;
    }
    pub unsafe fn VectorMax(this: *const Self) -> u32 {
        return (*(this as *const DynamicVectorClass)).VectorMax;
    }
    pub unsafe fn ActiveCount(this: *const Self) -> i32 {
        return (*(this as *const DynamicVectorClass)).ActiveCount;
    }
}
"""

SORT_Y = """impl ObjectClass {
    /* `OBJECT.CPP:612-619`: the shipped body is `assert(this != 0);
    ** assert(IsActive); return(Coord);`. The asserts are test-time assertions,
    ** not arithmetic; the returned coordinate is the closure's input. */
    pub unsafe fn Sort_Y(&self) -> u32 {
        return self.Coord;
    }
}
"""


def assert_shape(text: str) -> None:
    for marker in (
        "pub struct ObjectClass {\n    pub Coord: u32,\n}",
        "pub struct LayerClass {\n    Vector: *mut *mut ObjectClass,\n    VectorMax: u32,\n    IsAllocated: u32,\n    ActiveCount: i32,\n    GrowthStep: i32,\n}",
        "(*this).GrowthStep = 10;",
        "(*this).ActiveCount = 0;",
        "pub unsafe fn Submit(this: *mut Self, mut object: *const ObjectClass, mut sort: bool) -> bool",
        "pub unsafe fn Sort(this: *mut Self)",
        "pub unsafe fn Sorted_Add(this: *mut Self, object: *const ObjectClass) -> i32",
    ):
        if marker not in text:
            raise SystemExit("patch_layer_output: %s is missing" % marker)

    # The three live bodies' arithmetic, read off the shipped file.
    for marker in (
        # Submit: sorted insert or append.
        "return ((unsafe { LayerClass::Sorted_Add(this, object) }) != 0);",
        "DynamicVectorClass::Add(this, &mut _object)",
        # Sort: `for (index = 0; index < Count()-1; index++)` and the
        # `*(*this)[index+1] < *(*this)[index]` comparison.
        "while ((index) < ((unsafe { DynamicVectorClass::Count(this) }) - (1)))",
        "ObjectClass::operator_lt(",
        # Sorted_Add: `ActiveCount >= Length()`.
        ">= (unsafe { DynamicVectorClass::Length(this) })",
        "ObjectClass::operator_gt(",
        # The insertion shift: `for (i = ActiveCount-1; i >= index; i--)`.
        "let mut i: i32 = (((*this).ActiveCount) - (1));",
    ):
        if marker not in text:
            raise SystemExit("patch_layer_output: the shipped body `%s` changed" % marker)


def restore_sort_y(text: str) -> str:
    if "unsafe fn Sort_Y" in text:
        return text
    anchor = """impl ObjectClass {
    pub unsafe fn operator_lt(this: *const Self, object: *const ObjectClass) -> i32 {
        return (((unsafe { (*this).Sort_Y() }) < (unsafe { (*object).Sort_Y() })) as i32);
    }
    pub unsafe fn operator_gt(this: *const Self, object: *const ObjectClass) -> i32 {
        return (((unsafe { (*this).Sort_Y() }) > (unsafe { (*object).Sort_Y() })) as i32);
    }
}
"""
    if anchor not in text:
        raise SystemExit("patch_layer_output: the two shipped comparison operators changed")
    return text.replace(anchor, anchor + SORT_Y, 1)


def fix_frees(text: str) -> str:
    """Free the pointer array with the count it was allocated with."""
    text, count = DELETE_RE.subn(
        "{\n"
        "                let __p = self.Vector;\n"
        "                if !__p.is_null() {\n"
        "                    ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(\n"
        "                        __p,\n"
        "                        (self.VectorMax as usize),\n"
        "                    )))\n"
        "                }\n"
        "            }",
        text,
    )
    if count != 2:
        raise SystemExit(
            "patch_layer_output: found %d delete[] sites, expected 2" % count)
    if "cnc_malloc_usable_size" in text:
        raise SystemExit("patch_layer_output: a malloc_usable_size free survived")
    return text


def fix_placement_array(text: str) -> str:
    for old, new in ((CONSTRUCT_ARRAY_OLD, CONSTRUCT_ARRAY_NEW),
                     (RESIZE_ARRAY_OLD, RESIZE_ARRAY_NEW)):
        if old not in text:
            raise SystemExit("patch_layer_output: a placement-new branch changed")
        text = text.replace(old, new, 1)
    return text


def point_leaked_box(text: str) -> str:
    """`Box::leak(...)` yields `&mut [T]`; the shipped field is `T *`."""
    old_ctor = """                (*this).Vector = Box::leak(
                    (0..(size as usize))
                        .map(|_| std::ptr::null_mut())
                        .collect::<Box<[*mut ObjectClass]>>(),
                );"""
    new_ctor = """                (*this).Vector = Box::leak(
                    (0..(size as usize))
                        .map(|_| std::ptr::null_mut())
                        .collect::<Box<[*mut ObjectClass]>>(),
                )
                .as_mut_ptr();"""
    old_resize = """                newptr = Box::leak(
                    (0..(newsize as usize))
                        .map(|_| std::ptr::null_mut())
                        .collect::<Box<[*mut ObjectClass]>>(),
                );"""
    new_resize = """                newptr = Box::leak(
                    (0..(newsize as usize))
                        .map(|_| std::ptr::null_mut())
                        .collect::<Box<[*mut ObjectClass]>>(),
                )
                .as_mut_ptr();"""
    for old, new in ((old_ctor, new_ctor), (old_resize, new_resize)):
        if old not in text:
            raise SystemExit("patch_layer_output: an allocation site changed")
        text = text.replace(old, new, 1)
    return text


def rebind_base(text: str) -> str:
    """Rebind the base calls the flattening left naming the base."""
    start = text.index("impl LayerClass {")
    end = text.index("pub unsafe fn __cpp2rust_init_globals()")
    section = text[start:end]
    rewritten = section.count("DynamicVectorClass::")
    if rewritten < 8:
        raise SystemExit(
            "patch_layer_output: only %d base calls found, expected at least 8"
            % rewritten)
    section = section.replace("DynamicVectorClass::", "LayerClass::")
    text = text[:start] + section + text[end:]

    # The two virtual overrides come from the shipped header; the wrapper
    # calls them across the C ABI.
    for name in ("unsafe fn Init(&mut self)", "unsafe fn One_Time(&mut self)"):
        if name not in text:
            raise SystemExit("patch_layer_output: `%s` is missing" % name)
        text = text.replace(name, "pub " + name, 1)

    # Emit the wrappers after the last `LayerClass` impl and before the
    # globals hook.
    if "pub unsafe fn object_at(this: *const Self, index: u32)" in text:
        raise SystemExit("patch_layer_output: the wrappers are already present")
    anchor = "pub unsafe fn __cpp2rust_init_globals()"
    text = text.replace(anchor, WRAPPERS + "\n" + anchor, 1)

    if "DynamicVectorClass::" in text[start:text.index("impl LayerClass {", start + 1)]:
        raise SystemExit("patch_layer_output: a base call in the live bodies survived")
    return text


def main() -> int:
    if len(sys.argv) != 3:
        print("usage: patch_layer_output.py IN.rs OUT.rs", file=sys.stderr)
        return 2
    src, dst = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()

    assert_shape(text)
    text = restore_sort_y(text)
    text = fix_frees(text)
    text = fix_placement_array(text)
    text = point_leaked_box(text)
    text = rebind_base(text)

    # The free rewrite removed the only `c_void` use.
    text = text.replace("use std::ffi::{c_void};\n", "", 1)

    dst.write_text(text)
    print("patch_layer_output: %s -> %s (%d bytes)"
          % (src, dst, len(text.encode())))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
