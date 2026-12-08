#!/usr/bin/env python3
"""Apply the closure-specific fixes the `CacheStraw` translation needs.

`CacheStraw` is the smallest of the buffering family: it regulates how often
data is pulled from the rest of the chain (the original's comment calls it "a
regulating influence"), and it does no translation of its own. The translation
therefore needs only the standard pipe-family assembly:

1. **The base impl's braces.** `patch_pipe_dispatch.py` splices `Straw`'s
   method bodies into the derived impl without the impl's own braces, and
   leaves the last two collapsed onto one line. Restore both.

2. **The source segment.** The closure supplies no straw that *produces* data --
   `CacheStraw` is a filter -- so without one its own behaviour is unobservable.
   It is ordinary API, not migrated code: a `Straw` whose `Kind` is `Source` and
   whose `Source` field points at an owned buffer, with `straw_dispatch_Get`
   routing to it like any other segment. `Kind` must sit at the offset the
   derived types give it, because the dispatcher reads it through a
   `*mut Straw` prefix cast.

3. **The shims.** The dispatcher's derived-side entry point, `Get_From` through
   the base prefix, and the destructor: `Buffer`'s allocating constructor is
   lowered as a `Vec` that is `mem::forget`-ed, exactly as the original's
   `malloc` leaks it into the caller, so the drop has to reclaim it.

Usage: patch_cstraw_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path

IMPL_STRAW_OPEN = re.compile(r"impl Straw \n(\s*pub unsafe fn Get_From_4)")


def restore_base_impl(text: str) -> str:
    """Put back the braces `patch_pipe_dispatch.py` dropped."""
    text, n = IMPL_STRAW_OPEN.subn("impl Straw {\n\\1", text, count=1)
    if n != 1:
        raise SystemExit("patch_cstraw_output: base impl open brace not found")
    old = "return (0);\n    }}"
    if old not in text:
        raise SystemExit("patch_cstraw_output: base impl closing braces not found")
    text = text.replace(old, "return (0);\n    }\n}", 1)
    return text


def add_source_segment(text: str) -> str:
    """Add the `Source` stub segment the chain dispatch routes to."""
    arm = "StrawKind::CacheStraw => CacheStraw::Get_shim(&mut *(p as *mut CacheStraw), source, length),"
    if "StrawKind::Source" not in text:
        if arm not in text:
            raise SystemExit("patch_cstraw_output: dispatch arm not found")
        variant = re.search(r"(pub enum StrawKind \{[^}]*?CacheStraw = 1,)(\s*\})", text)
        if variant is None:
            raise SystemExit("patch_cstraw_output: StrawKind variant anchor not found")
        text = text.replace(
            variant.group(0),
            variant.group(1) + "\n    Source = 2," + variant.group(2),
            1,
        )
        text = text.replace(
            arm,
            arm + "\n            StrawKind::Source => crate::source_get(p, source, length),",
            1,
        )
    # The source field goes *after* `Kind`: the dispatcher reads `Kind` through
    # a `*mut Straw` prefix cast, so it must keep the offset the derived types
    # give it.
    kind_field = "    pub Kind: StrawKind,\n}"
    if "pub Source: *mut c_void" not in text:
        if text.count(kind_field) < 1:
            raise SystemExit("patch_cstraw_output: Straw Kind field not found")
        text = text.replace(
            kind_field,
            "    pub Kind: StrawKind,\n\n    /// A source straw's buffer state; null for every other"
            " segment.\n    pub Source: *mut c_void,\n}",
            1,
        )
    return text


def replace_free(text: str) -> str:
    """Spell the staging buffer's size instead of asking `malloc_usable_size`.

    `Buffer::Reset` frees the staging buffer, and cpp2rust lowers `free` on a
    pointer whose size the compiler does not know through `malloc_usable_size`
    -- a function nothing provides. The size *is* known: the allocating
    constructor made exactly `Size` bytes, so spelling that is both correct and
    the whole reason the free works.

    The count expression arrives either as the plain libc call or with the
    `cnc_` prefix the normaliser adds, and a substring rewrite of only the call
    would leave that prefix behind -- emitting `cnc_((*this).Size as usize)`,
    which does not compile. So the whole count expression is matched, prefix
    included, and replaced as one unit.
    """
    pattern = re.compile(
        r"(?:cnc_)?malloc_usable_size\(__p as \*mut c_void\)\s*\n\s*/\s*"
        r"::std::mem::size_of::<\(\)>\(\)"
    )
    text, n = pattern.subn("((*this).Size as usize)", text, count=1)
    if n != 1:
        raise SystemExit("patch_cstraw_output: free site not found")
    if "cnc_((*this).Size" in text or "malloc_usable_size" in text:
        raise SystemExit("patch_cstraw_output: a shim call survived the rewrite")
    return text


def emit_shims(text: str) -> str:
    """The dispatcher's entry point, the base-prefix call, and the destructor."""
    shims = """
impl CacheStraw {
    /// The dispatcher's entry into the derived `Get`.
    pub unsafe fn Get_shim(this: &mut Self, source: *mut c_void, slen: i32) -> i32 {
        Self::Get(this, source, slen)
    }

    /// `Straw::Get_From` through the base prefix (`Straw::Get_From_3`).
    pub unsafe fn get_from_shim(this: *mut Self, next: *mut Self) {
        let other: *mut Straw = if next.is_null() {
            std::ptr::null_mut()
        } else {
            next.cast::<Straw>()
        };
        Straw::Get_From_3(&mut *(this as *mut Straw), other)
    }

    /// The same, for a segment that is only borrowed through its base prefix.
    pub unsafe fn get_from_base_shim(this: *mut Self, next: *mut Straw) {
        Straw::Get_From_3(&mut *(this as *mut Straw), next)
    }

    /// `~CacheStraw`: the staging buffer the allocating constructor created.
    pub unsafe fn destroy_shim(this: &mut Self) {
        if !(this.BufferPtr.BufferPtr).is_null() && (this.BufferPtr.Size as usize) > 0 {
            drop(Vec::from_raw_parts(
                this.BufferPtr.BufferPtr as *mut std::ffi::c_char,
                this.BufferPtr.Size as usize,
                this.BufferPtr.Size as usize,
            ));
            this.BufferPtr.BufferPtr = std::ptr::null_mut();
        }
    }

    /// The staging capacity, in bytes.
    pub unsafe fn capacity(this: *const Self) -> i64 {
        Buffer::Get_Size(&(*this).BufferPtr)
    }

    /// The staged bytes still waiting to be served.
    pub unsafe fn staged(this: *const Self) -> i32 {
        (*this).Length
    }
}
"""
    if "fn Get_shim" not in text:
        text = text.rstrip() + "\n" + shims
    return text


def publish_api(text: str) -> str:
    """Make the crate's API methods reachable from the wrapper module."""
    for name in ("CacheStraw", "Buffer"):
        marker = "impl %s {" % name
        i = text.find(marker)
        if i < 0:
            raise SystemExit("patch_cstraw_output: impl %s not found" % name)
        depth = 0
        j = i + len(marker) - 1
        end = None
        while j < len(text):
            c = text[j]
            if c == "{":
                depth += 1
            elif c == "}":
                depth -= 1
                if depth == 0:
                    end = j
                    break
            j += 1
        assert end is not None, "impl %s is unbalanced" % name
        body = text[i:end]
        body = re.sub(r"\n(\s*)unsafe fn ", "\n\\1pub unsafe fn ", body)
        body = re.sub(r"\n(\s*)fn ", "\n\\1pub fn ", body)
        text = text[:i] + body + text[end:]
    return text


def main() -> int:
    if len(sys.argv) != 3:
        print(__doc__)
        return 2
    src, dst = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()
    text = replace_free(text)
    text = add_source_segment(text)
    text = restore_base_impl(text)
    text = emit_shims(text)
    text = publish_api(text)
    depth = text.count("{") - text.count("}")
    if depth != 0:
        raise SystemExit(f"patch_cstraw_output: braces unbalanced by {depth}")
    if "Get_shim" not in text:
        raise SystemExit("patch_cstraw_output: dispatcher shim lost")
    if "pub Source: *mut c_void" not in text:
        raise SystemExit("patch_cstraw_output: source field lost")
    dst.write_text(text)
    print(f"{src.name} -> {dst} ({dst.stat().st_size} bytes)")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())