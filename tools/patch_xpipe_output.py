#!/usr/bin/env python3
"""Apply the closure-specific fixes the `xstraw`/`xpipe` translation needs.

`REDALERT/XPIPE.CPP` is two classes: a `BufferPipe` over an in-memory
`Buffer`, and a `FilePipe` over a `FileClass` (the standalone crate;
`cnc_xstraw` carries the straw halves over the same closure). `tools/prepare_xstraw.py` gets them
as far as compiling C++ by routing `wwfile.h` at `xstub.h` -- a POSIX `FileClass`
spelled non-virtual, which is what lets cpp2rust emit the base's own members
instead of leaving the module's `File->Read(...)`/`File->Open(...)` calls
dangling.

The measured effect, in the order it was tried:

| Shape of `wwfile.h`'s `FileClass` | Result |
|---|---|
| shipped, pure virtuals, no bodies | the module's four classes lower; `FileClass`'s 15 members do not, and every `FileClass::Is_Open(...)`/`FileClass::Open_9(...)` call points at a definition that does not exist |
| routed at `xstub.h`, non-virtual inline | all 51 lower, including the base's 15 and the four derived classes' own |

So the closure is complete without the OS, and what the patch is left with is
small:

1. **Every struct's fields published.** cpp2rust leaves them private, and the
   wrapper reads and writes the buffer, the lengths, the chain pointers and the
   file pointer. Access is not layout, and nothing on the wire depends on it.
2. **`delete[]` spells its allocation.** `Buffer`'s allocating constructor makes
   `new char[Size]`, and cpp2rust's free divides `malloc_usable_size` by
   `size_of::<()>()` -- where `malloc_usable_size` reports the *rounded-up* size
   and `size_of::<()>()` is **zero**, so the division panics. The count the
   allocation was made with is the object's own `Size`, so that is what the free
   spells -- the shape `cnc_ramfile` and `cnc_bfiofile` spell.
3. **`libc` spellings onto the shim.** cpp2rust emits the stdio and errno
   constants qualified with `libc`, which this crate does not link, and its own
   `fread_unsafe`/`fwrite_unsafe`/`free_unsafe`/`strdup_unsafe` intrinsics; the
   shim spells all of them.
4. **Win32 `long` pinned to 32 bits.** cpp2rust spells the host's 64-bit
   `long` `::libc::c_long`; that (and `c_ulong`) maps to `i32`/`u32`, as
   does `xstub.h`'s `32000L` clamp literal. The host stdio boundary stays
   `i64` -- `cnc_fseek`/`cnc_ftell` take/return the host `long` -- and
   truncates to `i32` at the Win32 return.

Usage: patch_xpipe_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path

PUBLISHED = (
    "ChainTo", "ChainFrom",
    "File", "HasOpened",
    "BufferPtr", "Index",
    "Rights", "BiasStart", "Handle", "Filename", "Allocated", "Size",
)

# cpp2rust's spelling -> the value the DOS headers gave the same name. The errno
# values are the POSIX/Linux ones.
CONSTANTS = (
    ("EBADF", "9"),
    ("ENOENT", "2"),
    ("ENOMEM", "12"),
    ("ENOSPC", "28"),
    ("SEEK_CUR", "1 /* SEEK_CUR */"),
    ("SEEK_SET", "0 /* SEEK_SET */"),
    ("SEEK_END", "2 /* SEEK_END */"),
)

# cpp2rust's `delete[]` shape, over the buffer `Buffer`'s allocating constructor
# made. It divides by `size_of::<()>()`, which is zero, so the division panics
# rather than frees.
ALLOCATION_FREE = (
    "let mut __p = (*this).BufferPtr;\n"
    "                if !__p.is_null() {\n"
    "                    ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(\n"
    "                        __p,\n"
    "                        cnc_malloc_usable_size(__p as *mut c_void)\n"
    "                            / ::std::mem::size_of::<()>(),\n"
    "                    )))\n"
    "                }"
)
# The allocation was `new char[Size]`, so the free spells exactly that length.
LENGTH_FREE = (
    "let mut __p = (*this).BufferPtr;\n"
    "                if !__p.is_null() {\n"
    "                    let __len = (*this).Size.max(0) as usize;\n"
    "                    if __len != 0 {\n"
    "                        ::std::mem::drop(Box::from_raw(\n"
    "                            ::std::slice::from_raw_parts_mut(__p, __len),\n"
    "                        ))\n"
    "                    }\n"
    "                }"
)


def publish_state(text: str) -> str:
    """Make each struct's own state reachable from the wrapper.

    A single global pass rather than a per-struct loop: these names appear as
    struct fields and nowhere else in the generated code, and a per-struct loop
    would carry stale offsets -- the same trap `patch_bfiofile_output.py` records.
    """
    pattern = re.compile(
        r"\n(\s*)(pub\s+)?(%s):" % "|".join(re.escape(n) for n in PUBLISHED))
    text = pattern.sub(lambda m: "\n%spub %s:" % (m.group(1), m.group(3)), text)
    for name in PUBLISHED:
        if re.search(r"\n\s*pub %s\s*:" % re.escape(name), text) is None:
            raise SystemExit("patch_xpipe_output: %s is still private" % name)
    return text


def publish_methods(text: str) -> str:
    """Make every method of every impl block reachable.

    cpp2rust leaves the members of some impl blocks private and others public
    -- which block got merged with which decides it -- and the wrapper has to
    call all of them. Access is not layout, and nothing on the wire depends on
    it, so this normalises the visibility the other crates' generated code
    already has.
    """
    spans = []
    for match in re.finditer(r"^impl (\w+) \{", text, re.M):
        brace = match.end() - 1
        depth = 0
        for k in range(brace, len(text)):
            if text[k] == "{":
                depth += 1
            elif text[k] == "}":
                depth -= 1
                if depth == 0:
                    spans.append((match.start(), k + 1))
                    break
    out = text
    # Last-first, so the earlier spans stay valid as the edits shift the text.
    # cpp2rust indents some blocks' members and leaves others at column zero, so
    # this is a pattern rather than a fixed string.
    for start, end in sorted(spans, reverse=True):
        block = out[start:end]
        block = re.sub(r"\n(\s*)(pub\s+)?unsafe fn ", r"\n\1pub unsafe fn ", block)
        out = out[:start] + block + out[end:]
    return out


def spell_the_free(text: str) -> str:
    """`delete[]` spells the allocation its matching `new[]` made."""
    if ALLOCATION_FREE not in text:
        raise SystemExit(
            "patch_xpipe_output: the buffer free's `malloc_usable_size` shape is missing")
    text = text.replace(ALLOCATION_FREE, LENGTH_FREE, 1)
    if "size_of::<()>" in text:
        raise SystemExit("patch_xpipe_output: a zero-sized division survived")
    return text


def emit_pipe_end(text: str) -> str:
    """Re-emit `Pipe::End`, the base member the normaliser merges away.

    The shipped `Pipe` declares `virtual int End(void) {return(Flush());}`
    inline, and cpp2rust folds that body into the derived override instead of
    emitting it once on the base -- so `Pipe::End` has no definition at all,
    while `FilePipe::End` (after the pipe-inherited pass) calls it. The body is
    one line from the shipped header, and its `Flush()` dispatches to
    `Pipe::Flush` because neither derived class overrides `Flush`.
    """
    # Only the *definition* is a reason to stop, not the call the pipe-inherited
    # pass left behind.
    base_pipe = re.search(r"impl Pipe \{", text)
    if base_pipe:
        span = text[base_pipe.start():text.index("\n}\n", base_pipe.end())]
        if re.search(r"fn End\(", span):
            raise SystemExit("patch_xpipe_output: the base's `End` is already emitted")
    tail = """
// `Pipe::End`: the base's inline member, re-emitted from its shipped body. Its
// `Flush()` reaches `Pipe::Flush` -- the chain flush -- because neither
// `BufferPipe` nor `FilePipe` overrides it.
impl Pipe {
    pub unsafe fn End(&mut self) -> i32 {
        return (unsafe { self.Flush() });
    }
}
"""
    return text.rstrip("\n") + "\n" + tail


def route_libc(text: str) -> str:
    text = text.replace("fread_unsafe(", "cnc_fread(")
    text = text.replace("fwrite_unsafe(", "cnc_fwrite(")
    text = text.replace("free_unsafe(", "cnc_free(")
    text = text.replace("strdup_unsafe(", "cnc_strdup(")
    # cpp2rust spells `errno` as a call returning a *location*, so the
    # generated code dereferences it; the shim's accessor returns the value.
    text = text.replace("(*cpp2rust_errno_unsafe())", "cnc_errno()")
    if "cpp2rust_errno_unsafe" in text:
        raise SystemExit("patch_xpipe_output: an un-dereferenced errno access survived")
    for name in ("fopen", "fclose", "fflush", "fseek", "ftell"):
        text = text.replace("libc::%s(" % name, "cnc_%s(" % name)
    # Win32 `long` is 32 bits. The two `fseek` casts are the shape
    # exception: their inner cast already widened the Win32 value to
    # the host `long` the `cnc_fseek` shim takes, so the outer cast
    # (to the pinned `i32`) drops away instead of narrowing it back.
    if text.count("(pos as i64) as ::libc::c_long") != 1:
        raise SystemExit("patch_xpipe_output: the Seek fseek cast shape changed")
    if text.count("0_i64 as ::libc::c_long") != 1:
        raise SystemExit("patch_xpipe_output: the Size fseek cast shape changed")
    text = text.replace("(pos as i64) as ::libc::c_long", "(pos as i64)")
    text = text.replace("0_i64 as ::libc::c_long", "0_i64")
    text = text.replace("::libc::c_long", "i32")
    text = text.replace("::libc::c_ulong", "u32")
    text = text.replace("libc::c_long", "i32")
    text = text.replace("libc::c_ulong", "u32")
    # `32000L` in xstub.h's Read/Write clamp: a Win32 `long` literal.
    if text.count("32000_i64") != 4 or text.count("(size as i64)") != 4:
        raise SystemExit("patch_xpipe_output: the 32000L clamp shape changed")
    text = text.replace("32000_i64", "32000_i32")
    text = text.replace("(size as i64)", "(size as i32)")
    text = text.replace("::libc::FILE", "c_void")
    for name, value in CONSTANTS:
        text = text.replace("::libc::%s" % name, value)
        text = text.replace("libc::%s" % name, value)
    if re.search(r"\blibc::", text):
        raise SystemExit("patch_xpipe_output: a libc-qualified name survived")
    return text


def main() -> int:
    if len(sys.argv) != 3:
        print(__doc__)
        return 2
    src, dest = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()

    for struct_name in ("FileClass", "FilePipe", "BufferPipe", "Pipe", "Buffer"):
        if "pub struct %s {" % struct_name not in text:
            raise SystemExit(
                "patch_xpipe_output: the struct `%s` is missing" % struct_name)
    for method in ("Read", "Write", "Seek", "Size", "Open_8", "Open_9",
                   "Is_Open", "Is_Available", "Close", "Set_Name", "Bias"):
        if "fn %s(" % method not in text:
            raise SystemExit(
                "patch_xpipe_output: the base method `%s` is missing" % method)
    for method in ("Is_Valid", "Valid_File"):
        if "fn %s(" % method not in text:
            raise SystemExit(
                "patch_xpipe_output: the pipe helper `%s` is missing" % method)
    for method in ("Put", "End"):
        if "fn %s(" % method not in text:
            raise SystemExit(
                "patch_xpipe_output: the pipe method `%s` is missing" % method)

    text = publish_state(text)
    text = publish_methods(text)
    text = spell_the_free(text)
    text = emit_pipe_end(text)
    text = route_libc(text)

    depth = text.count("{") - text.count("}")
    if depth != 0:
        raise SystemExit("patch_xpipe_output: braces unbalanced by %d" % depth)

    dest.write_text(text)
    print("patch_xpipe_output: %d bytes written to %s" % (len(text), dest))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())