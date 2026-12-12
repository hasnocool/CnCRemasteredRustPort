#!/usr/bin/env bash
# Re-translate cpp/extracted/lcwpipe (LCWPipe). Closure: lcwpipe.cpp,
# lcw.cpp (the codec it drives) and pipe.cpp (its base class).
#
# Six post-steps are asserted, in this order:
#   1. normalize_cpp2rust.py         -- generic cpp2rust fixes
#   2. patch_pipe_inherited.py       -- inherited calls must hit the base impl
#   3. patch_pipe_dispatch.py        -- dynamic dispatch through the chain
#   4. hand assembly                 -- base impl brace, Sink field, sink
#                                       dispatch arms, private-method shims,
#                                       and the LCW_Comp alias
#   5. src/lcw_comp.rs               -- the ASM compressor, ported
#
# Why step 5 is a separate file and not a patch: LCW_Comp lives in LCWCOMP.ASM.
# cpp2rust emits the call and leaves the symbol undefined, and the port is real
# logic, not a mechanical rewrite, so it is reviewed on its own terms. The
# harness verifies it by feeding its output to the *real* LCW_Uncomp and
# requiring the original bytes back.
#
# The numbered name cpp2rust picks for the call differs per translation unit
# (LCW_Comp_1 here, LCW_Comp_2 in cnc_lcwstraw), so the port defines one stable
# name and this step aliases whatever number appears.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"
cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

cd cpp/extracted/lcwpipe
python3 - <<'PY'
import json, os, re

def args(file):
    return [
        "clang", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
        "-DTRUE_FALSE_DEFINED", "-I.", "-c", file, "-o", file + ".o",
    ]

files = ["lcwpipe.cpp", "lcw.cpp", "pipe.cpp"]
json.dump(
    [{"directory": os.getcwd(), "file": f, "arguments": args(f)} for f in files],
    open("compile_commands.json", "w"),
    indent=1,
)
PY
find "$root/cpp/extracted/lcwpipe" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"
rm -f lcwpipe.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o lcwpipe.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/lcwpipe/lcwpipe.raw.rs /tmp/cnc_lcwpipe.1.rs
python3 tools/patch_pipe_inherited.py /tmp/cnc_lcwpipe.1.rs /tmp/cnc_lcwpipe.2.rs Pipe:LCWPipe
python3 tools/patch_pipe_dispatch.py /tmp/cnc_lcwpipe.2.rs /tmp/cnc_lcwpipe.3.rs "Pipe:LCWPipe" --methods Put,Flush
python3 - <<'PY'
import pathlib, re
p = pathlib.Path("rust/cnc_lcwpipe/src/generated.rs")
t = pathlib.Path("/tmp/cnc_lcwpipe.3.rs").read_text()
t, n = re.subn(r"impl Pipe\s*\n(\s*pub unsafe fn Put_To_6)",
               "impl Pipe {\n\\1", t, count=1)
assert n == 1, "base impl brace not restored"
t = t.replace('        return (0);\n    }}', '        return (0);\n    }\n}')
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
    LCWPipe = 1,
}''', '''pub enum PipeKind {
    Pipe = 0,
    LCWPipe = 1,
    Sink = 2,
}''', 1)
t = t.replace(
    '            PipeKind::LCWPipe => LCWPipe::Put_shim(&mut *(p as *mut LCWPipe), source, length),',
    '            PipeKind::LCWPipe => LCWPipe::Put_shim(&mut *(p as *mut LCWPipe), source, length),\n'
    '            PipeKind::Sink => crate::sink_put(p, source, length),', 1)
t = t.replace(
    '            PipeKind::LCWPipe => LCWPipe::Flush_shim(&mut *(p as *mut LCWPipe)),',
    '            PipeKind::LCWPipe => LCWPipe::Flush_shim(&mut *(p as *mut LCWPipe)),\n'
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
    pub unsafe fn destroy_shim(this: &mut Self) {
        Self::__destruct(this)
    }
    unsafe fn __destruct(this: &mut Self) {
        let n: usize = (((*this).BlockSize + (*this).SafetyMargin) as usize);
        if !((*this).Buffer).is_null() {
            drop(Vec::from_raw_parts((*this).Buffer, n, n));
            (*this).Buffer = std::ptr::null_mut();
        }
        if !((*this).Buffer2).is_null() {
            drop(Vec::from_raw_parts((*this).Buffer2, n, n));
            (*this).Buffer2 = std::ptr::null_mut();
        }
    }
'''
t = t.replace("impl LCWPipe {", "impl LCWPipe {" + shims, 1)
# LCW_Comp is defined in src/lcw_comp.rs under one stable name; alias whatever
# number cpp2rust picked for the call, and drop the extern declaration the
# normalizer emitted (it would shadow the definition).
comp_names = sorted(set(re.findall(r'\b(LCW_Comp_\d+)\s*\(', t)))
t = re.sub(r'extern "C" \{ pub fn LCW_Comp_\d+\([^)]*\) -> i32; \}\n', '', t)
aliases = "\n".join(f"pub use crate::lcw_comp::LCW_Comp_Port as {n};" for n in comp_names)
t = t.replace("pub unsafe fn __cpp2rust_init_globals() {",
              aliases + "\n\npub unsafe fn __cpp2rust_init_globals() {")
assert "'for_body: loop" not in t, "normalizer label promotion regressed"
assert "PipeKind::Sink" in t, "sink dispatch arm missing"
assert comp_names, "LCW_Comp call not found"
assert f"LCW_Comp_Port as {comp_names[0]}" in t, "compressor alias missing"
p.write_text(t)
print("post-steps applied; LCW_Comp aliases:", comp_names)
PY
cp cpp/extracted/lcwpipe/lcwpipe.raw.rs rust/cnc_lcwpipe/generated/lcwpipe.raw.rs
rm -f cpp/extracted/lcwpipe/compile_commands.json cpp/extracted/lcwpipe/lcwpipe.raw.rs
echo "done"
