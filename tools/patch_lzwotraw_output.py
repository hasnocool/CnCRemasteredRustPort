#!/usr/bin/env python3
"""Apply the closure-specific fixes the ``lzwotraw`` translation needs.

``REDALERT/LZWOTRAW.CPP`` is an LZW filter on top of the LZO1X
compressor/decompressor. It inherits from ``Straw`` and overrides ``Get`` to
accumulate a block, compress or decompress it, and serve the result.

The closure is four translation units: ``lzwotraw.cpp``, ``lzo1x_c.cpp``,
``lzo1x_d.cpp`` and ``straw.cpp`` (the base class).

The post-steps run before this one are ``normalize_cpp2rust.py``,
``patch_pipe_inherited.py`` and ``patch_pipe_dispatch.py``. What remains is the
same hand assembly the LZO straw needed:

  - restore the base ``impl Straw {`` brace the dispatch splice removed, and
    add the matching close brace before the next top-level item;
  - add the source-fixture field/variant/arm the harness and the tests use to
    feed the chain (ordinary API, not migrated code);
  - add the dispatcher's entry shims and the destructor shim, which frees the
    two staging buffers the shipped constructor allocates.

The post-pass first asserts the shipped shape: the enum's two values, the
block header's two ``u16`` fields, every ``LZWStraw`` field, and both LZO1X
functions.

Usage: patch_lzwotraw_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path


def find_struct(text: str, name: str):
    """Return (start, body) for `struct name { ... }`, body between braces."""
    m = re.search(r"struct\s+" + re.escape(name) + r"\s*\{", text)
    if not m:
        return None
    start = m.end() - 1
    depth = 0
    for i, ch in enumerate(text[start:], start=start):
        if ch == '{':
            depth += 1
        elif ch == '}':
            depth -= 1
            if depth == 0:
                return m.start(), text[start + 1:i]
    raise SystemExit(f"patch_lzwotraw_output: unbalanced braces in struct {name}")


def assert_const(text: str, name: str) -> None:
    if not re.search(r"pub const\s+" + re.escape(name) + r"\b", text):
        raise SystemExit(f"patch_lzwotraw_output: missing constant {name}")


def assert_struct_field(text: str, struct_name: str, field_name: str,
                        field_type: str = None) -> None:
    found = find_struct(text, struct_name)
    if not found:
        raise SystemExit(f"patch_lzwotraw_output: struct {struct_name} not found")
    _, body = found
    pat = re.compile(rf"\b{re.escape(field_name)}\s*:\s*{re.escape(field_type)}") \
        if field_type else re.compile(rf"\b{re.escape(field_name)}\b")
    if not pat.search(body):
        raise SystemExit(
            f"patch_lzwotraw_output: {struct_name} missing field {field_name}")


def assert_function(text: str, name: str) -> None:
    if not re.search(rf"fn\s+{re.escape(name)}\s*\(", text):
        raise SystemExit(f"patch_lzwotraw_output: function {name} not found")


def assert_shape(text: str) -> None:
    """The shipped shape, before any rewrite."""
    assert_const(text, "LZWStraw_CompControl_COMPRESS")
    assert_const(text, "LZWStraw_CompControl_DECOMPRESS")
    # The two shipped block-header counts are 16-bit, back to back.
    assert_struct_field(text, "anon_0", "CompCount", "u16")
    assert_struct_field(text, "anon_0", "UncompCount", "u16")
    for field in ("Control", "Counter", "Buffer", "Buffer2", "BlockSize",
                  "BlockHeader"):
        assert_struct_field(text, "LZWStraw", field)
    assert_function(text, "lzo1x_1_compress_2")
    assert_function(text, "lzo1x_decompress_1")


def restore_base_impl(text: str) -> str:
    """The dispatch splice removes `impl Straw`'s open and close braces."""
    text, n = re.subn(r"impl Straw\s*\n(\s*pub unsafe fn Get_From)",
                      "impl Straw {\n\\1", text, count=1)
    if n != 1:
        raise SystemExit("patch_lzwotraw_output: base impl open brace not restored")
    text, n = re.subn(
        r"(return\s*\(\s*0\s*\)\s*;\s*\n\s*\})\}(\s*\n(?:const _: \(\) = assert!\([\s\S]*?\);\n)*)pub type LZWStraw_CompControl",
        r"\1\n}\2pub type LZWStraw_CompControl", text, count=1)
    if n != 1:
        raise SystemExit("patch_lzwotraw_output: base impl close brace not restored")
    return text


def add_source_fixture(text: str) -> str:
    """Add the source-fixture field, enum variant and dispatch arm."""
    needle = "    pub Kind: StrawKind,\n}"
    if needle not in text:
        raise SystemExit("patch_lzwotraw_output: base Kind field shape changed")
    text = text.replace(needle, (
        "    pub Kind: StrawKind,\n"
        "    /// A source straw's `SourceState`; null for every other segment.\n"
        "    pub Source: *mut c_void,\n"
        "}"), 1)

    text, n = re.subn(r"(pub enum StrawKind \{[^}]*LZWStraw = 1,)(\s*\})",
                      r"\1\n    Source = 2,\2", text, count=1)
    if n != 1:
        raise SystemExit("patch_lzwotraw_output: Source variant not added")

    arm = ("            StrawKind::LZWStraw => LZWStraw::Get_shim("
           "&mut *(p as *mut LZWStraw), source, length),")
    if arm not in text:
        raise SystemExit("patch_lzwotraw_output: LZWStraw dispatch arm missing")
    text = text.replace(
        arm,
        arm + "\n            StrawKind::Source => crate::source_get(p, source, length),",
        1)
    return text


SHIMS = """
// ---------------------------------------------------------------------------
// Hand assembly: the shims the dispatcher and the wrapper need.
// ---------------------------------------------------------------------------

impl Straw {
    /// `Straw::Get_From` through the base prefix (`Straw::Get_From_4`).
    pub unsafe fn get_from_shim(this: *mut Self, next: *mut Straw) {
        Straw::Get_From_4(this, next)
    }
}

impl LZWStraw {
    /// The dispatcher's entry into the derived `Get`.
    pub unsafe fn Get_shim(this: &mut Self, source: *mut c_void, length: i32) -> i32 {
        LZWStraw::Get(this, source, length)
    }

    /// `~LZWStraw`: frees the two staging buffers the constructor allocated.
    pub unsafe fn destroy_shim(this: &mut Self) {
        let size = (*this).BlockSize as usize;
        if !(*this).Buffer.is_null() && size > 0 {
            drop(Vec::from_raw_parts((*this).Buffer, size, size));
            (*this).Buffer = std::ptr::null_mut();
        }
        let size2 = size + ::std::mem::size_of::<anon_0>();
        if !(*this).Buffer2.is_null() && size2 > 0 {
            drop(Vec::from_raw_parts((*this).Buffer2, size2, size2));
            (*this).Buffer2 = std::ptr::null_mut();
        }
    }
}
"""


def main() -> int:
    if len(sys.argv) != 3:
        print("Usage: patch_lzwotraw_output.py IN.rs OUT.rs", file=sys.stderr)
        return 1

    text = Path(sys.argv[1]).read_text()

    assert_shape(text)
    text = restore_base_impl(text)
    text = add_source_fixture(text)
    text = text.rstrip() + "\n" + SHIMS

    if "StrawKind::Source" not in text:
        raise SystemExit("patch_lzwotraw_output: source dispatch arm missing")
    if "goto!" in text:
        raise SystemExit("patch_lzwotraw_output: goto lowering reintroduced")

    Path(sys.argv[2]).write_text(text)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())