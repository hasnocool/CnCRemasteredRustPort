#!/usr/bin/env python3
"""Apply the closure-specific fixes the `BufferIOFileClass` translation needs.

`REDALERT/BFIOFILE.CPP` is a buffered file object: it caches part of a disk
file in RAM and commits the changes on `Close`. `tools/prepare_bfiofile.py`
gets it as far as compiling C++ by routing the base at `bfiostub.h` -- which
spells `RawFileClass`'s raw primitives over stdio, **non-virtual**, so that
cpp2rust emits them into `impl RawFileClass` rather than leaving the module's
seven qualified base calls dangling.

The measured effect of that one property is worth recording, because it is the
whole unit:

| Shape of the base | Result |
|---|---|
| `virtual` members declared, no bodies (the shipped closure) | the module's fourteen methods lower; the base's twenty-one do not, and `RawFileClass::Open_13(this, ...)` points at a definition that does not exist |
| non-virtual, inline | all 35 lower: the base's 21 into `impl RawFileClass`, the module's 14 into `impl BufferIOFileClass`, and the qualified calls keep their `RawFileClass::` spelling |

So the module's seven qualified calls arrive spelled `RawFileClass::Open_13(this,
rights)`, where `this` is a `*mut BufferIOFileClass`. That is the non-virtual
dispatch the C++ makes, and it is what this patch relies on; everything below
is the closure it needs.

1. **The base's fields hoisted, at the front.** cpp2rust emits `BufferIOFileClass`
   with only its own sixteen fields, and `RawFileClass` with the base's six. The
   derived's methods never read a base field directly -- every one of them goes
   through a qualified `RawFileClass::` call -- but those calls reinterpret
   `*mut BufferIOFileClass` as `*mut RawFileClass`, which is only sound when the
   base's six fields sit at the derived's offset zero in the same order. C++'s
   single inheritance gives exactly that, and so does a `#[repr(C)]` struct that
   declares them first. The normaliser's `hoist_base_fields` performs
   this flatten via `hierarchy.json` (hoist_only pair), since it recovers
   the base/derived pairs from the manifest when this translation has no
   `unsafe impl Base for Derived` marker: the base is a real
   `impl RawFileClass` instead of a trait impl.
2. **The receiver cast.** `RawFileClass::X(this, ...)` inside `impl
   BufferIOFileClass` spells `this as *mut RawFileClass`. Inside `impl
   RawFileClass` nothing changes: there the receiver already has that type.
3. **The `delete[]` shape.** `Cache` allocates `new char[BufferSize]`, and
   `Free` frees it. cpp2rust lowers the free through
   `malloc_usable_size(...) / size_of::<()>()`, where `malloc_usable_size`
   reports the *rounded-up* size and `size_of::<()>()` is **zero**, so the
   division panics. The count the allocation was made with is the object's own
   `BufferSize`, so that is what the free spells -- the shape `cnc_ramfile`
   spells.
4. **`libc` spellings onto the shim.** The base's stdio calls arrive as
   `libc::fopen`/`fclose`/`fseek`/`ftell` and cpp2rust's own
   `fread_unsafe`/`fwrite_unsafe`, mapped onto `cnc_support::libcshim`'s
   `cnc_*` names; `::libc::FILE` becomes the shim's `*mut c_void`; and the
   errno and `SEEK_*` constants become the POSIX values the DOS headers gave
   the same names.

Usage: patch_bfiofile_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path

# Every field of both structs, published for the wrapper and, in the base's
# case, needed at the derived's offset zero. Access is not layout; layout is
# what matters here, and the order below is `bfiostub.h`'s declaration order.
BASE_FIELDS = ("Rights", "BiasStart", "BiasLength", "Handle", "Filename",
               "Allocated")
DERIVED_FIELDS = ("IsAllocated", "IsOpen", "IsDiskOpen", "IsCached", "IsChanged",
                  "UseBuffer", "BufferRights", "Buffer", "BufferSize", "BufferPos",
                  "BufferFilePos", "BufferChangeBeg", "BufferChangeEnd",
                  "FileSize", "FilePos", "TrueFileStart")

# `bfiostub.h` spells the constants the DOS headers gave; the Rust side spells
# the POSIX values.
CONSTANTS = (
    ("EACCES", "13"),
    ("EBADF", "9"),
    ("EINVAL", "22"),
    ("EIO", "5"),
    ("ENOENT", "2"),
    ("ENOMEM", "12"),
    ("ENOSPC", "28"),
    ("SEEK_CUR", "1 /* SEEK_CUR */"),
    ("SEEK_SET", "0 /* SEEK_SET */"),
    ("SEEK_END", "2 /* SEEK_END */"),
)

# cpp2rust's `delete[]` shape, over the buffer `Cache` allocated. It divides by
# `size_of::<()>()`, which is zero, so the division panics rather than frees.
ALLOCATION_FREE = (
    "let mut __p = (*this).Buffer;\n"
    "                    if !__p.is_null() {\n"
    "                        ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(\n"
    "                            __p,\n"
    "                            cnc_malloc_usable_size(__p as *mut c_void)\n"
    "                                / ::std::mem::size_of::<()>(),\n"
    "                        )))\n"
    "                    }"
)
# The allocation was `new char[BufferSize]`, so the free spells exactly that
# length -- the count the allocation side used.
LENGTH_FREE = (
    "let mut __p = (*this).Buffer;\n"
    "                    if !__p.is_null() {\n"
    "                        let __len = (*this).BufferSize.max(0) as usize;\n"
    "                        if __len != 0 {\n"
    "                            ::std::mem::drop(Box::from_raw(\n"
    "                                ::std::slice::from_raw_parts_mut(__p, __len),\n"
    "                            ))\n"
    "                        }\n"
    "                    }"
)

BASE = "RawFileClass"
DERIVED = "BufferIOFileClass"




def strip_hoist_blank_lines(text: str, expected: dict) -> str:
    """Remove blank lines the normaliser's hoist inserted in derived
    struct bodies (one after each hoisted block)."""
    for name, count in expected.items():
        marker = "pub struct %s {" % name
        i = text.index(marker)
        brace = i + len(marker) - 1
        depth = 0
        for k in range(brace, len(text)):
            if text[k] == "{":
                depth += 1
            elif text[k] == "}":
                depth -= 1
                if depth == 0:
                    break
        lines = text[brace + 1:k].split("\n")
        inner = lines[1:-1]
        kept = [line for line in inner if line.strip()]
        removed = len(inner) - len(kept)
        if removed != count:
            raise SystemExit(
                "patch_bfiofile_output: %s has %d hoist blank lines, "
                "expected %d" % (name, removed, count))
        text = (text[:brace + 1] + "\n" + "\n".join(kept) + "\n"
                + text[k:])
    return text


def impl_blocks(text: str):
    """Yield (start, end, type) for each `impl Type { ... }` in the file."""
    for match in re.finditer(r"^impl (\w+) \{", text, re.M):
        brace = match.end() - 1
        depth = 0
        for k in range(brace, len(text)):
            if text[k] == "{":
                depth += 1
            elif text[k] == "}":
                depth -= 1
                if depth == 0:
                    yield (match.start(), k + 1, match.group(1))
                    break


def cast_receiver(text: str) -> str:
    """`RawFileClass::X(this, ...)` inside the derived spells the cast the C++
    single-inheritance layout makes sound. Inside the base's own impl the
    receiver already has the right type, so nothing changes there.

    Two spellings of the receiver arrive: a bare `this`, and cpp2rust's
    `(this).cast_const()` for the `const` methods. Both become a raw-pointer
    cast, which Rust allows from a `*mut` or a `*const` source either way."""
    out = text
    # Reverse order: each edit shifts the offsets of everything after it, so
    # the last block first keeps the earlier spans valid.
    blocks = sorted(impl_blocks(text), reverse=True)
    for start, end, kind in blocks:
        if kind != DERIVED:
            continue
        block = out[start:end]
        # The bare `this` form first. The cast_const form is spelled
        # `RawFileClass::X((this).cast_const())`, whose receiver is parenthesised,
        # so the bare pattern cannot reach it; the other order would, and would
        # rewrite a cast that was already right.
        block = re.sub(r"\b%s::(\w+)\(this\b" % re.escape(BASE),
                       lambda m: "%s::%s(this as *mut %s" % (BASE, m.group(1), BASE),
                       block)
        block = re.sub(r"\b%s::(\w+)\(\(this\)\.cast_const\(\)\)" % re.escape(BASE),
                       lambda m: "%s::%s(this as *const %s)" % (BASE, m.group(1), BASE),
                       block)
        out = out[:start] + block + out[end:]
    if "this as *mut RawFileClass" not in out:
        raise SystemExit("patch_bfiofile_output: no mutable receiver was cast")
    if "this as *const RawFileClass" not in out:
        raise SystemExit("patch_bfiofile_output: no const receiver was cast")
    return out


def publish_state(text: str) -> str:
    """Make both structs' fields reachable from the wrapper."""
    for struct_name, fields in ((BASE, BASE_FIELDS), (DERIVED, BASE_FIELDS + DERIVED_FIELDS)):
        marker = "pub struct %s {" % struct_name
        i = text.index(marker)
        j = text.index("\n}\n", i)
        body = text[i:j]
        for name in fields:
            body = re.sub(r"\n(\s*)(pub\s+)?%s:" % re.escape(name),
                          lambda m: "\n%spub %s:" % (m.group(1), name), body)
        text = text[:i] + body + text[j:]
    for name in BASE_FIELDS + DERIVED_FIELDS:
        if re.search(r"\n\s*pub %s\s*:" % re.escape(name), text) is None:
            raise SystemExit("patch_bfiofile_output: %s is still private" % name)
    return text


def spell_the_free(text: str) -> str:
    """`delete[]` spells the allocation its matching `new[]` made."""
    if ALLOCATION_FREE not in text:
        raise SystemExit(
            "patch_bfiofile_output: the buffer free's `malloc_usable_size` "
            "shape is missing")
    text = text.replace(ALLOCATION_FREE, LENGTH_FREE, 1)
    if "size_of::<()>" in text:
        raise SystemExit("patch_bfiofile_output: a zero-sized division survived")
    return text


def route_libc(text: str) -> str:
    """`libc` spellings onto the shim's names and the POSIX values."""
    # The stdio calls: cpp2rust's own intrinsics first (the normaliser strips
    # the `libcc2rs::` prefix, leaving the bare name), then libc's own.
    text = text.replace("fread_unsafe(", "cnc_fread(")
    text = text.replace("fwrite_unsafe(", "cnc_fwrite(")
    text = text.replace("free_unsafe(", "cnc_free(")
    text = text.replace("remove_0(", "cnc_remove(")
    # cpp2rust spells `errno` as a call returning a *location*, so the
    # generated code dereferences it; the shim's accessor returns the value.
    text = text.replace("(*cpp2rust_errno_unsafe())", "cnc_errno()")
    if "cpp2rust_errno_unsafe" in text:
        raise SystemExit(
            "patch_bfiofile_output: an un-dereferenced errno access survived")
    for name in ("fopen", "fclose", "fflush", "fseek", "ftell"):
        text = text.replace("libc::%s(" % name, "cnc_%s(" % name)
    text = text.replace("::libc::c_long", "i64")
    text = text.replace("::libc::FILE", "c_void")
    for name, value in CONSTANTS:
        text = text.replace("::libc::%s" % name, value)
        text = text.replace("libc::%s" % name, value)
    if re.search(r"\blibc::", text):
        raise SystemExit("patch_bfiofile_output: a libc-qualified name survived")
    return text


def main() -> int:
    if len(sys.argv) != 3:
        print(__doc__)
        return 2
    src, dest = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()

    if "pub struct %s {" % DERIVED not in text:
        raise SystemExit("patch_bfiofile_output: the struct is missing")
    if "impl %s {" % BASE not in text:
        raise SystemExit("patch_bfiofile_output: the base's impl is missing")
    for method in ("Cache", "Free", "Commit", "Read", "Write", "Seek", "Size",
                   "Open_10", "Open_11", "Close", "Is_Available", "Is_Open",
                   "Set_Name"):
        if "fn %s(" % method not in text:
            raise SystemExit(
                "patch_bfiofile_output: the derived method `%s` is missing" % method)
    for method in ("Open_13", "Raw_Seek", "Bias", "File_Name", "Error"):
        if "fn %s(" % method not in text:
            raise SystemExit(
                "patch_bfiofile_output: the base method `%s` is missing" % method)

    text = strip_hoist_blank_lines(text, {DERIVED: 1})
    text = cast_receiver(text)
    text = publish_state(text)
    text = spell_the_free(text)
    text = route_libc(text)

    depth = text.count("{") - text.count("}")
    if depth != 0:
        raise SystemExit("patch_bfiofile_output: braces unbalanced by %d" % depth)

    dest.write_text(text)
    print("patch_bfiofile_output: %d bytes written to %s" % (len(text), dest))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())