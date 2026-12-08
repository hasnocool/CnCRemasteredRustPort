#!/usr/bin/env bash
# Re-translate cpp/extracted/blowpipe (BlowPipe). Closure: blowpipe.cpp,
# blowfish.cpp (the engine it drives) and pipe.cpp (its base class).
#
# Six post-steps are asserted, in this order:
#   1. normalize_cpp2rust.py        -- generic cpp2rust fixes
#   2. patch_pipe_inherited.py      -- inherited calls must hit the base impl
#   3. patch_pipe_dispatch.py       -- dynamic dispatch through the chain
#   4. hand assembly                -- base impl brace, Sink field, sink dispatch
#                                       arms, private-method shims
#
# Step 1 carries the label->loop restriction: promoting *every* `'name: {` to
# `'name: loop {` turns cpp2rust's labelled loop bodies into infinite loops.
# Here that would run the Blowfish key schedule past the end of `P_Encrypt`.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"
cpp2rust="${CPP2RUST:-/tmp/opencode/cpp2rust/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

cd cpp/extracted/blowpipe
python3 - <<'PY'
import json, os

def args(file):
    return [
        "clang", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
        "-DTRUE_FALSE_DEFINED", "-I.", "-c", file, "-o", file + ".o",
    ]

files = ["blowpipe.cpp", "blowfish.cpp", "pipe.cpp"]
json.dump(
    [{"directory": os.getcwd(), "file": f, "arguments": args(f)} for f in files],
    open("compile_commands.json", "w"),
    indent=1,
)
PY
rm -f blowpipe.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o blowpipe.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/blowpipe/blowpipe.raw.rs /tmp/cnc_blowpipe.1.rs
python3 tools/patch_pipe_inherited.py /tmp/cnc_blowpipe.1.rs /tmp/cnc_blowpipe.2.rs Pipe:BlowPipe
python3 tools/patch_pipe_dispatch.py /tmp/cnc_blowpipe.2.rs /tmp/cnc_blowpipe.3.rs "Pipe:BlowPipe" --methods Put,Flush
python3 - <<'PY'
import pathlib
import re
p = pathlib.Path("rust/cnc_blowpipe/src/generated.rs")
t = pathlib.Path("/tmp/cnc_blowpipe.3.rs").read_text()
t, n = re.subn(r"impl Pipe\s*\n(\s*pub unsafe fn Put_To_6)",
               "impl Pipe {\n\\1", t, count=1)
assert n == 1, "base impl brace not restored"
t = t.replace('        return (0);\n    }}', '        return (0);\n    }\n}')
# The sink field, in the base and in the derived prefix, so the base prefix
# cast reaches it.
t = t.replace('''    pub Kind: PipeKind,
}
impl Pipe {''', '''    pub Kind: PipeKind,
    /// A sink pipe's `SinkState`; null for every other segment.
    pub Sink: *mut c_void,
}
impl Pipe {''', 1)
lines = t.split("\n")
i = next(j for j, l in enumerate(lines) if j > 50 and l.strip() == "pub Kind: PipeKind,")
lines.insert(i + 1, "    /// A sink pipe's `SinkState`; null for every other segment.")
lines.insert(i + 2, "    pub Sink: *mut c_void,")
t = "\n".join(lines)
t = t.replace('''pub enum PipeKind {
    Pipe = 0,
    BlowPipe = 1,
}''', '''pub enum PipeKind {
    Pipe = 0,
    BlowPipe = 1,
    Sink = 2,
}''', 1)
t = t.replace(
    '            PipeKind::BlowPipe => BlowPipe::Put_shim(&mut *(p as *mut BlowPipe), source, length),',
    '            PipeKind::BlowPipe => BlowPipe::Put_shim(&mut *(p as *mut BlowPipe), source, length),\n'
    '            PipeKind::Sink => crate::sink_put(p, source, length),', 1)
t = t.replace(
    '            PipeKind::BlowPipe => BlowPipe::Flush_shim(&mut *(p as *mut BlowPipe)),',
    '            PipeKind::BlowPipe => BlowPipe::Flush_shim(&mut *(p as *mut BlowPipe)),\n'
    '            PipeKind::Sink => crate::sink_flush(p),', 1)
shims = '''    pub unsafe fn put_from_shim(this: *mut Self, next: *mut Self) {
        let chain: &mut Pipe = unsafe { &mut *this.cast::<Pipe>() };
        let other: *mut Pipe = if next.is_null() {
            std::ptr::null_mut()
        } else {
            next.cast::<Pipe>()
        };
        Pipe::Put_To_5(chain, other)
    }
    pub unsafe fn get_from_base_shim(this: *mut Self, next: *mut Pipe) {
        let chain: &mut Pipe = unsafe { &mut *this.cast::<Pipe>() };
        Pipe::Put_To_5(chain, next)
    }
    pub unsafe fn Put_shim(this: &mut Self, source: *const c_void, slen: i32) -> i32 {
        Self::Put(this, source, slen)
    }
    pub unsafe fn Flush_shim(this: &mut Self) -> i32 {
        Self::Flush(this)
    }
    pub unsafe fn key_shim(this: &mut Self, key: *const c_void, length: i32) {
        Self::Key(this, key, length)
    }
    pub unsafe fn destroy_shim(this: &mut Self) {
        Self::__destruct(this)
    }
    unsafe fn __destruct(this: &mut Self) {
        if !((*this).BF).is_null() {
            drop(Box::from_raw((*this).BF));
            (*this).BF = std::ptr::null_mut();
        }
    }
'''
t = t.replace("impl BlowPipe {", "impl BlowPipe {" + shims, 1)
assert "'for_body: loop" not in t, "normalizer label promotion regressed"
assert "PipeKind::Sink" in t, "sink dispatch arm missing"
p.write_text(t)
print("post-steps applied")
PY
cp cpp/extracted/blowpipe/blowpipe.raw.rs rust/cnc_blowpipe/generated/blowpipe.raw.rs
rm -f cpp/extracted/blowpipe/compile_commands.json cpp/extracted/blowpipe/blowpipe.raw.rs
echo "done"
