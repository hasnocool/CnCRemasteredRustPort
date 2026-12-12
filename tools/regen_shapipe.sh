#!/usr/bin/env bash
# Re-translate cpp/extracted/shapipe (SHAPipe). Closure: shapipe.cpp,
# sha.cpp (the engine it drives) and pipe.cpp (its base class), plus the
# trimmed xpipe.cpp (BufferPipe only -- its FilePipe needs FileClass, which
# was the original E0038 blocker).
#
# Five post-steps are asserted, in this order:
#   1. normalize_cpp2rust.py        -- generic cpp2rust fixes
#   2. patch_sha_output.py          -- the 32-bit `unsigned long` pinning for
#                                      the SHA engine (this closure carries it)
#   3. patch_pipe_inherited.py      -- base-qualified calls hit the base impl
#   4. patch_pipe_dispatch.py       -- Put/Flush dispatch through the chain
#   5. hand assembly                -- base impl brace, `}}` collapse, sink
#                                      field + sink dispatch arms, and the
#                                      Put/Flush/put_to/construct shims
#
# The segment is held in an UnsafeCell at the wrapper: `SHAPipe::Result` is a
# C++ const method that caches into the engine, and a `*mut` derived from
# `&self` is undefined behaviour that miscompiles in release builds (the
# documented cnc_sha lesson).
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"
cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

cd cpp/extracted/shapipe
python3 - <<'PY'
import json, os

def args(file):
    return [
        "clang", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
        "-DTRUE_FALSE_DEFINED", "-I.", "-c", file, "-o", file + ".o",
    ]

files = ["shapipe.cpp", "sha.cpp", "pipe.cpp", "xpipe.cpp"]
json.dump(
    [{"directory": os.getcwd(), "file": f, "arguments": args(f)} for f in files],
    open("compile_commands.json", "w"), indent=1,
)
PY
find "$root/cpp/extracted/shapipe" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"
rm -f shapipe.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o shapipe.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/shapipe/shapipe.raw.rs /tmp/cnc_shapipe.1.rs
python3 tools/patch_sha_output.py /tmp/cnc_shapipe.1.rs /tmp/cnc_shapipe.1s.rs
mv /tmp/cnc_shapipe.1s.rs /tmp/cnc_shapipe.1.rs
python3 tools/patch_pipe_inherited.py /tmp/cnc_shapipe.1.rs /tmp/cnc_shapipe.2.rs Pipe:SHAPipe
python3 tools/patch_pipe_dispatch.py /tmp/cnc_shapipe.2.rs /tmp/cnc_shapipe.3.rs "Pipe:SHAPipe" --methods Put,Flush
python3 - <<'PY'
import pathlib, re
p = pathlib.Path("rust/cnc_shapipe/src/generated.rs")
t = pathlib.Path("/tmp/cnc_shapipe.3.rs").read_text()

# Step 4 splices the base impl body without its braces; restore the open one.
t, n = re.subn(r"impl Pipe\s*\n(\s*pub unsafe fn Put_To)",
               "impl Pipe {\n\\1", t, count=1)
assert n == 1, "base impl brace not restored"

# cpp2rust collapses the last two braces of the base impl onto one line.
t, n = re.subn(r"(return\s*\(\s*0\s*\)\s*;)\s*\n\s*\}\}",
               r"\1\n}\n}", t, count=1)
assert n == 1, "base impl closing braces not split"

# The sink fixture field in the base and the Sink dispatch variant, so a
# write-side chain ends in something observable.
t = t.replace("""    pub Kind: PipeKind,
}
impl Pipe {""", """    pub Kind: PipeKind,
    /// A sink pipe's `SinkState`; null for every other segment.
    pub Sink: *mut c_void,
}
impl Pipe {""", 1)
t, n = re.subn(r"(pub enum PipeKind \{[^}]*SHAPipe = 1,)(\s*\})",
               r"\1\n    Sink = 2,\2", t, count=1)
assert n == 1, "Sink variant not added"
t = t.replace(
    "PipeKind::SHAPipe => SHAPipe::Put_shim(&mut *(p as *mut SHAPipe), source, length),",
    "PipeKind::SHAPipe => SHAPipe::Put_shim(&mut *(p as *mut SHAPipe), source, length),\n"
    "            PipeKind::Sink => crate::sink_put(p, source, length),", 1)
t = t.replace(
    "PipeKind::SHAPipe => SHAPipe::Flush_shim(&mut *(p as *mut SHAPipe)),",
    "PipeKind::SHAPipe => SHAPipe::Flush_shim(&mut *(p as *mut SHAPipe)),\n"
    "            PipeKind::Sink => crate::sink_flush(p),", 1)

# `Result` is called on the SHA member through a const cast; the signature is
# `&mut Self`, so the cast must match.
t = re.sub(r"(&raw )const (\(\*this\)\.SHA[,)])", r"\1mut \2", t)

shims = """
// ---------------------------------------------------------------------------
// Hand assembly: the shims the dispatcher and the wrapper need.
// ---------------------------------------------------------------------------

impl Pipe {
    /// `Pipe::Put_To` through the base prefix (`Pipe::Put_To_6`).
    pub unsafe fn put_to_shim(this: *mut Self, pipe: *mut Pipe) {
        Pipe::Put_To_6(this, pipe)
    }
}

impl SHAPipe {
    /// The dispatcher's entries into the derived `Put`/`Flush`.
    pub unsafe fn Put_shim(this: *mut Self, source: *const c_void, length: i32) -> i32 {
        SHAPipe::Put(&mut *this, source, length)
    }

    pub unsafe fn Flush_shim(this: *mut Self) -> i32 {
        // SHAPipe has no Flush of its own (the C++ class defines only Put and
        // Result); the inherited `Pipe::Flush` forwards down the chain.
        Pipe::Flush(&mut *(this as *mut Self).cast::<Pipe>())
    }

    /// The constructor: `SHAPipe(void) {}` initialises its `SHAEngine` member,
    /// whose default constructor is `Init()` (the SHA accumulator). cpp2rust
    /// drops that, and a zeroed accumulator hashes wrong.
    pub unsafe fn construct(this: &mut Self) {
        SHAEngine::Init(&raw mut (*this).SHA);
    }
}
"""
t = t.rstrip() + "\n" + shims
assert "PipeKind::Sink" in t, "sink dispatch arm missing"
assert "goto!" not in t, "goto lowering reintroduced"

# `BufferPipe`'s constructor calls `Buffer(buffer, length)` -- the base-class
# subobject construction -- but cpp2rust emits no `Buffer::construct_1` in this
# closure: the numbering gap leaves the call dangling. `Buffer(void *, long)` is
# `BufferPtr = ptr; Size = size; IsAllocated = false;` no matter what it is
# numbered, so it is emitted inside the existing `impl Buffer` block, where the
# call needs it.
ctor = (
    "    /// `Buffer(void *, long)`: a borrowed pointer with a size. cpp2rust\n"
    "    /// numbers the constructors per closure and emitted none here, so the\n"
    "    /// derived `BufferPipe` constructor had nothing to call.\n"
    "    pub unsafe fn construct_1(this: *mut Self, buffer: *mut c_void, length: i32) {\n"
    "        (&raw mut (*this).BufferPtr).write(buffer);\n"
    "        (&raw mut (*this).Size).write(length);\n"
    "        (&raw mut (*this).IsAllocated).write(false);\n"
    "    }\n"
)
anchor = "impl Buffer {\n"
if anchor not in t:
    raise AssertionError("Buffer impl block not found")
t = t.replace(anchor, anchor + ctor, 1)
assert "pub unsafe fn construct_1(this: *mut Self, buffer: *mut c_void, length: i32)" in t, \
    "Buffer(void *, long) not emitted"
assert "Buffer::construct_1(&raw mut (*this).BufferPtr" in t, "the call site is gone"
p.write_text(t)
print("post-steps applied")
PY
cd "$root"
cp cpp/extracted/shapipe/shapipe.raw.rs rust/cnc_shapipe/generated/shapipe.raw.rs
rm -f cpp/extracted/shapipe/compile_commands.json cpp/extracted/shapipe/shapipe.raw.rs
echo "done"