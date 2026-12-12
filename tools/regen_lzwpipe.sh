#!/usr/bin/env bash
# Re-translate cpp/extracted/lzwpipe (LZWPipe). Closure: lzwpipe.cpp,
# lzo1x_c.cpp (the LZW engine it drives) and pipe.cpp (its base class).
#
# Five post-steps are asserted, in this order:
#   1. normalize_cpp2rust.py        -- generic cpp2rust fixes (including the
#                                      top-level layout split the pipe patches
#                                      and this hand assembly rely on)
#   2. patch_pipe_inherited.py      -- base-qualified calls must hit the base
#   3. patch_pipe_dispatch.py       -- dynamic dispatch through the chain
#   4. hand assembly                -- base impl brace (an artifact of step 3's
#                                      body splice), `}}` collapse, Sink field
#                                      in base and derived, Sink dispatch arms,
#                                      and the Put/Flush/put_to shims
#   5. a zero-goto assertion: the lzo1x_c closure carries the state-machine
#      rewrite, and cpp2rust must not reintroduce a goto lowering.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"
cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

cd cpp/extracted/lzwpipe
python3 - <<'PY'
import json, os

def args(file):
    return [
        "clang", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
        "-DTRUE_FALSE_DEFINED", "-I.", "-c", file, "-o", file + ".o",
    ]

files = ["lzwpipe.cpp", "lzw.cpp", "buff.cpp", "xstraw.cpp", "xpipe.cpp", "straw.cpp", "pipe.cpp"]
json.dump(
    [{"directory": os.getcwd(), "file": f, "arguments": args(f)} for f in files],
    open("compile_commands.json", "w"), indent=1,
)
PY
find "$root/cpp/extracted/lzwpipe" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"
rm -f lzwpipe.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o lzwpipe.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/lzwpipe/lzwpipe.raw.rs /tmp/cnc_lzwpipe.1.rs
python3 tools/patch_pipe_inherited.py /tmp/cnc_lzwpipe.1.rs /tmp/cnc_lzwpipe.2.rs Pipe:LZWPipe
python3 tools/patch_pipe_dispatch.py /tmp/cnc_lzwpipe.2.rs /tmp/cnc_lzwpipe.3.rs "Pipe:LZWPipe" --methods Put,Flush
python3 - <<'PY'
import pathlib, re
p = pathlib.Path("rust/cnc_lzwpipe/src/generated.rs")
t = pathlib.Path("/tmp/cnc_lzwpipe.3.rs").read_text()

# Step 3 splices the base impl body without its braces; restore the open one.
# cpp2rust's spacing varies run to run, so match both shapes.
t, n = re.subn(r"impl Pipe\s*\n(\s*pub unsafe fn Put_To_6)",
               "impl Pipe {\n\\1", t, count=1)
assert n == 1, "base impl brace not restored"

# cpp2rust collapses the last two braces of the base impl onto one line.
t, n = re.subn(r"(return\s*\(\s*0\s*\)\s*;)\s*\n\s*\}\}",
               r"\1\n}\n}", t, count=1)
assert n == 1, "base impl closing braces not split"

# The sink field, in the base and in the derived prefix, so the base prefix
# cast reaches it.
t = t.replace("""    pub Kind: PipeKind,
}
impl Pipe {""", """    pub Kind: PipeKind,
    /// A sink pipe's `SinkState`; null for every other segment.
    pub Sink: *mut c_void,
}
impl Pipe {""", 1)
lines = t.split("\n")
i = next(j for j, l in enumerate(lines) if j > 20 and l.strip() == "pub Kind: PipeKind,")
lines.insert(i + 1, "    /// A sink pipe's `SinkState`; null for every other segment.")
lines.insert(i + 2, "    pub Sink: *mut c_void,")
t = "\n".join(lines)
t, n = re.subn(r"(pub enum PipeKind \{[^}]*LZWPipe = 1,)(\s*\})",
               r"\1\n    Sink = 2,\2", t, count=1)
assert n == 1, "Sink variant not added"
t = t.replace(
    "PipeKind::LZWPipe => LZWPipe::Put_shim(&mut *(p as *mut LZWPipe), source, length),",
    "PipeKind::LZWPipe => LZWPipe::Put_shim(&mut *(p as *mut LZWPipe), source, length),\n"
    "            PipeKind::Sink => crate::sink_put(p, source, length),", 1)
t = t.replace(
    "PipeKind::LZWPipe => LZWPipe::Flush_shim(&mut *(p as *mut LZWPipe)),",
    "PipeKind::LZWPipe => LZWPipe::Flush_shim(&mut *(p as *mut LZWPipe)),\n"
    "            PipeKind::Sink => crate::sink_flush(p),", 1)
shims = """
// ---------------------------------------------------------------------------
// Hand assembly: the shims the dispatcher and the wrapper need. The generated
// `Put`/`Flush` are private to this module, so the shims live here where the
// visibility reaches, and the wrapper drives everything through them.
// ---------------------------------------------------------------------------

impl Pipe {
    /// `Pipe::Put_To` through the base prefix (`Pipe::Put_To_6`).
    pub unsafe fn put_to_shim(this: *mut Self, pipe: *mut Pipe) {
        Pipe::Put_To_6(this, pipe)
    }
}

impl LZWPipe {
    /// The dispatcher's entry into the derived `Put`.
    pub unsafe fn Put_shim(this: &mut Self, source: *const c_void, length: i32) -> i32 {
        LZWPipe::Put(this, source, length)
    }

    /// The dispatcher's entry into the derived `Flush`.
    pub unsafe fn Flush_shim(this: &mut Self) -> i32 {
        LZWPipe::Flush(this)
    }

    /// `~LZWPipe`: frees the two staging buffers the constructor allocated.
    ///
    /// The normalizer strips the generated `DestructibleUnsafe` impl, so the
    /// destructor body lives here. The buffers were allocated with
    /// `Vec::from_elem(_, BlockSize + SafetyMargin)` and leaked, so the exact
    /// length is known and the same allocator frees them.
    pub unsafe fn destroy_shim(this: &mut Self) {
        let size = ((*this).BlockSize + (*this).SafetyMargin) as usize;
        if !(*this).Buffer.is_null() && size > 0 {
            drop(Vec::from_raw_parts((*this).Buffer, size, size));
            (*this).Buffer = std::ptr::null_mut();
        }
        if !(*this).Buffer2.is_null() && size > 0 {
            drop(Vec::from_raw_parts((*this).Buffer2, size, size));
            (*this).Buffer2 = std::ptr::null_mut();
        }
    }
}
"""
t = t.rstrip() + "\n" + shims
# `LZWEngine lzw;` runs the constructor, which is Reset(): every dict
# entry becomes UNUSED (CodeValue = -1). cpp2rust lowered the local as
# `std::mem::zeroed()`, which leaves CodeValue = 0 and makes
# Find_Child_Node never see an unused slot -- the two compressors
# diverged (the harness caught it: the streams differed from the first
# block). Restore the reset.
old = "let mut lzw: LZWEngine = std::mem::zeroed();"
n = t.count(old)
assert n >= 1, "no LZWEngine local found"
t = t.replace(old, old + "\n    LZWEngine::Reset(&raw mut lzw);")
assert "PipeKind::Sink" in t, "sink dispatch arm missing"

assert "goto!" not in t, "goto lowering reintroduced -- state machine regressed"
p.write_text(t)
print("post-steps applied")
PY
cp cpp/extracted/lzwpipe/lzwpipe.raw.rs rust/cnc_lzwpipe/generated/lzwpipe.raw.rs
rm -f cpp/extracted/lzwpipe/compile_commands.json cpp/extracted/lzwpipe/lzwpipe.raw.rs
echo "done"
