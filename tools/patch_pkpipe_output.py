#!/usr/bin/env python3
"""Apply the closure-specific fixes the PKPipe translation needs.

`tools/patch_pkpipe_output.py` is the pipe-side twin of
`tools/patch_pkstraw_output.py`. The two closures share the key machinery
(`pk.cpp`, `mp.cpp`, `blowfish.cpp`, `random.cpp`, `sha.cpp`), so the fixes for
that machinery are the same; what differs is the dispatch family (`Pipe` with
`Put`, not `Straw` with `Get`) and the direction of the data flow.

1. **The base impl's braces.** `patch_pipe_dispatch.py` splices `Pipe`'s method
   bodies into the derived impl without the impl's own braces, and leaves the
   last two collapsed onto one line. Restore both.

2. **The dispatcher's entry point.** `Kind::PKPipe` dispatches into
   `PKPipe::Put_shim`, which no C++ declaration corresponds to; emit it.

3. **`Int::Error`.** `int.h` declares `static int Error;` and the inline methods
   assign to it, but no translation unit in the project defines it. cpp2rust
   lowers every reference to a `LazyCell` and emits no definition, so the
   generated file refers to a name that does not exist. Declare the lowered
   static and route the one assignment through it.

4. **The chain surgery.** `PKPipe` embeds a `BlowPipe` member and chains both
   objects through the base prefix. cpp2rust emits those stores as
   `&mut member as *mut BlowPipe`, which cannot be assigned to the base's
   `*mut Pipe` pointer; both need the base-prefix cast the C++ implicit
   conversion provides.

5. **A sink segment.** This closure supplies no pipe that *consumes* data --
   `PKPipe` is a filter -- so without one the whole chain is unobservable. It is
   ordinary API, not migrated code: a `Pipe` whose `Kind` is `Sink` and whose
   `Sink` field points at the buffer to fill, with `pipe_dispatch_Put` routing
   to it like any other segment.

Usage: patch_pkpipe_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path

IMPL_PIPE_OPEN = re.compile(r"impl Pipe \n(\s*pub unsafe fn Put_To_6)")


def fix_error_static(text: str) -> str:
    """Declare the static `int.h` never defines and route the assignment."""
    if "Error_9" not in text:
        return text
    if "pub static Error_9:" not in text:
        decl = "pub static Error_9: std::sync::OnceLock<i32> = std::sync::OnceLock::new();\n"
        i = text.find("impl Int_64_ {")
        if i < 0:
            raise SystemExit("patch_pkpipe_output: Int_64_ impl not found")
        text = text[:i] + decl + text[i:]
    old = "(*std::cell::LazyCell::force_mut(&mut *&raw mut Error_9)) = (unsafe {"
    if old in text:
        new = (
            "{\n"
            "        let _e = Error_9.get_or_init(|| 0_i32);\n"
            "        unsafe { *(&raw const *_e as *mut i32) = (unsafe {"
        )
        text = text.replace(old, new, 1)
        tail = "                64,\n            )\n        });\n        return result;"
        fixed = "                64,\n            ) } );\n        }\n    }\n        return result;"
        if tail not in text:
            raise SystemExit("patch_pkpipe_output: exponent-mod tail not found")
        text = text.replace(tail, fixed, 1)
    return text


def restore_base_impl(text: str) -> str:
    """Put back the braces `patch_pipe_dispatch.py` dropped."""
    text, n = IMPL_PIPE_OPEN.subn("impl Pipe {\n\\1", text, count=1)
    if n != 1:
        raise SystemExit("patch_pkpipe_output: base impl open brace not found")
    old = "return (0);\n    }}"
    if old not in text:
        raise SystemExit("patch_pkpipe_output: base impl closing braces not found")
    text = text.replace(old, "return (0);\n    }\n}", 1)
    return text


def add_sink_segment(text: str) -> str:
    """Add the `Sink` stub segment the chain dispatch routes to.

    The closure supplies no pipe that *consumes* data -- `PKPipe` is a filter--
    so without one the whole chain is unobservable. It is ordinary API, not
    migrated code: a `Pipe` whose `Kind` is `Sink` and whose `Sink` field points
    at the buffer to fill.
    """
    arm = "PipeKind::PKPipe => PKPipe::Put_shim(&mut *(p as *mut PKPipe), source, length),"
    if "PipeKind::Sink" not in text:
        if arm not in text:
            raise SystemExit("patch_pkpipe_output: dispatch arm not found")
        variant = re.search(r"(pub enum PipeKind \{[^}]*?BlowPipe = \d+,)(\s*\})", text)
        if variant is None:
            raise SystemExit("patch_pkpipe_output: PipeKind variant anchor not found")
        text = text.replace(
            variant.group(0),
            variant.group(1) + "\n    Sink = 3," + variant.group(2),
            1,
        )
        text = text.replace(
            arm,
            arm + "\n            PipeKind::Sink => crate::sink_put(p, source, length),",
            1,
        )
    pipe_field = """pub struct Pipe {
    pub ChainTo: *mut Pipe,
    pub ChainFrom: *mut Pipe,
"""
    # `Kind` must keep the offset the derived types give it: the dispatcher
    # reads it through a `*mut Pipe` prefix cast, and `patch_pipe_dispatch`
    # appends it after `ChainFrom` in every segment. The sink field therefore
    # goes *after* `Kind`, not before it.
    kind_field = "    pub Kind: PipeKind,\n}"
    if "pub Sink: *mut c_void" not in text:
        if pipe_field not in text:
            raise SystemExit("patch_pkpipe_output: Pipe fields not found")
        if text.count(kind_field) < 1:
            raise SystemExit("patch_pkpipe_output: Pipe Kind field not found")
        text = text.replace(
            kind_field,
            "    pub Kind: PipeKind,\n\n    /// A sink segment's buffer state; null for every other"
            " segment.\n    pub Sink: *mut c_void,\n}",
            1,
        )
    return text


def emit_shims(text: str) -> str:
    """The dispatcher's derived-side entry point, and the casts the base needs."""
    shim = """
impl BlowPipe {
    /// The dispatcher's entry into the derived `Put`.
    pub unsafe fn Put_shim(this: &mut Self, source: *const c_void, length: i32) -> i32 {
        BlowPipe::Put(this, source, length)
    }

    /// `BlowPipe::Key` leaks the engine (`Box::leak`), exactly as the original
    /// `new BlowfishEngine` does, so the destructor must reclaim it.
    pub unsafe fn destroy_shim(this: &mut Self) {
        if !(this.BF).is_null() {
            drop(Box::from_raw(this.BF));
            this.BF = std::ptr::null_mut();
        }
    }
}

impl PKPipe {
    /// The dispatcher's entry into the derived `Put`.
    pub unsafe fn Put_shim(this: &mut Self, source: *const c_void, length: i32) -> i32 {
        PKPipe::Put(this, source, length)
    }

    /// `Pipe::Put_To` on the derived override, which is what the C++
    /// `pkpipe.Put_To(&sink)` calls: it also links the embedded blowfish pipe
    /// into the chain, which the base prefix alone would not.
    pub unsafe fn put_to_shim(this: *mut Self, next: *mut Pipe) {
        Self::Put_To_2(&mut *this, next)
    }

    /// `~PKPipe`: frees the blowfish engine the first `Key` call allocated.
    pub unsafe fn destroy_shim(this: &mut Self) {
        BlowPipe::destroy_shim(&mut this.BF)
    }
}
"""
    if "fn Put_shim" not in text:
        text = text.rstrip() + "\n" + shim
    casts = [
        # `Put_To_2`'s: the embedded blowfish pipe chains in both directions.
        (
            "(*pipe).ChainFrom = (&mut self.BF as *mut BlowPipe);",
            "(*pipe).ChainFrom = (&mut self.BF as *mut BlowPipe as *mut Pipe);",
        ),
        (
            "self.BF.ChainFrom = (self as *mut PKPipe);",
            "self.BF.ChainFrom = (self as *mut PKPipe as *mut Pipe);",
        ),
        (
            "self.ChainTo = (&mut self.BF as *mut BlowPipe);",
            "self.ChainTo = (&mut self.BF as *mut BlowPipe as *mut Pipe);",
        ),
    ]
    for old, new in casts:
        if old in text:
            text = text.replace(old, new)
    if "(*pipe).ChainFrom = (&mut self.BF as *mut BlowPipe);" in text:
        raise SystemExit("patch_pkpipe_output: chain cast not applied")
    return text


def publish_api(text: str) -> str:
    """Make the crate's API methods reachable from the wrapper module.

    cpp2rust leaves every non-virtual method private, so the wrapper (a sibling
    module of `generated`) cannot call them. Only the classes the wrapper
    drives are published: `PKPipe`, `BlowPipe` and `RandomStraw`.
    """
    for name in ("PKPipe", "BlowPipe", "RandomStraw"):
        marker = "impl %s {" % name
        i = text.find(marker)
        if i < 0:
            raise SystemExit("patch_pkpipe_output: impl %s not found" % name)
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
    text = fix_error_static(text)
    text = add_sink_segment(text)
    text = restore_base_impl(text)
    text = emit_shims(text)
    text = publish_api(text)
    depth = text.count("{") - text.count("}")
    if depth != 0:
        raise SystemExit(f"patch_pkpipe_output: braces unbalanced by {depth}")
    if "Put_shim" not in text:
        raise SystemExit("patch_pkpipe_output: dispatcher shim lost")
    if "Error_9" not in text:
        raise SystemExit("patch_pkpipe_output: Error static lost")
    dst.write_text(text)
    print(f"{src.name} -> {dst} ({dst.stat().st_size} bytes)")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())