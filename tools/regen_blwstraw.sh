#!/usr/bin/env bash
# Re-translate cpp/extracted/blwstraw (BlowStraw). Closure: blwstraw.cpp,
# blowfish.cpp (the engine it drives) and straw.cpp (its base class).
#
# Six post-steps are asserted, in this order:
#   1. normalize_cpp2rust.py         -- generic cpp2rust fixes
#   2. patch_pipe_inherited.py       -- inherited calls must hit the base impl
#   3. patch_pipe_dispatch.py        -- dynamic dispatch through the chain
#   4. hand assembly                 -- base impl brace, Source field, dispatch
#                                        arm for the source straw, shims
#
# Step 1 matters here for a reason worth naming: the label->loop promotion is
# restricted to labels that `goto!` actually targets. Promoting every label
# turns cpp2rust's `'for_body: { ... }` (a plain labelled block for a loop
# body) into an infinite `loop` with no exit condition, which ran until it
# wrote past the end of `BlowfishEngine::P_Encrypt` and segfaulted.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"
cpp2rust="${CPP2RUST:-/tmp/opencode/cpp2rust/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

cd cpp/extracted/blwstraw
python3 - <<'PY'
import json, os

def args(file):
    return [
        "clang", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
        "-DTRUE_FALSE_DEFINED", "-I.", "-c", file, "-o", file + ".o",
    ]

files = ["blwstraw.cpp", "blowfish.cpp", "straw.cpp"]
json.dump(
    [{"directory": os.getcwd(), "file": f, "arguments": args(f)} for f in files],
    open("compile_commands.json", "w"),
    indent=1,
)
PY
rm -f blwstraw.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o blwstraw.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/blwstraw/blwstraw.raw.rs /tmp/cnc_blwstraw.1.rs
python3 tools/patch_pipe_inherited.py /tmp/cnc_blwstraw.1.rs /tmp/cnc_blwstraw.2.rs Straw:BlowStraw
python3 tools/patch_pipe_dispatch.py /tmp/cnc_blwstraw.2.rs /tmp/cnc_blwstraw.3.rs "Straw:BlowStraw" --methods Get
python3 - <<'PY'
import pathlib
import re
p = pathlib.Path("rust/cnc_blwstraw/src/generated.rs")
t = pathlib.Path("/tmp/cnc_blwstraw.3.rs").read_text()
t, n = re.subn(r"impl Straw\s*\n(\s*pub unsafe fn Get_From_4)",
               "impl Straw {\n\\1", t, count=1)
assert n == 1, "base impl brace not restored"
# The source-straw field, in the base and in the derived prefix, so the base
# prefix cast reaches it.
t = t.replace('''    pub Kind: StrawKind,
}
impl Straw {''', '''    pub Kind: StrawKind,
    /// A source straw's `SourceState`; null for every other segment.
    pub Source: *mut c_void,
}
impl Straw {''', 1)
lines = t.split("\n")
i = next(j for j, l in enumerate(lines) if j > 50 and l.strip() == "pub Kind: StrawKind,")
lines.insert(i + 1, "    /// A source straw's `SourceState`; null for every other segment.")
lines.insert(i + 2, "    pub Source: *mut c_void,")
t = "\n".join(lines)
t = t.replace('''pub enum StrawKind {
    Straw = 0,
    BlowStraw = 1,
}''', '''pub enum StrawKind {
    Straw = 0,
    BlowStraw = 1,
    Source = 2,
}''', 1)
t = t.replace(
    '            StrawKind::BlowStraw => BlowStraw::Get_shim(&mut *(p as *mut BlowStraw), source, length),',
    '            StrawKind::BlowStraw => BlowStraw::Get_shim(&mut *(p as *mut BlowStraw), source, length),\n'
    '            StrawKind::Source => crate::source_get(p, source, length),', 1)
shims = '''    pub unsafe fn get_from_shim(this: *mut Self, next: *mut Self) {
        let chain: &mut Straw = unsafe { &mut *this.cast::<Straw>() };
        let other: *mut Straw = if next.is_null() {
            std::ptr::null_mut()
        } else {
            next.cast::<Straw>()
        };
        Straw::Get_From_3(chain, other)
    }
    pub unsafe fn get_from_base_shim(this: *mut Self, next: *mut Straw) {
        let chain: &mut Straw = unsafe { &mut *this.cast::<Straw>() };
        Straw::Get_From_3(chain, next)
    }
    pub unsafe fn Get_shim(this: &mut Self, source: *mut c_void, slen: i32) -> i32 {
        Self::Get(this, source, slen)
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
t = t.replace("impl BlowStraw {", "impl BlowStraw {" + shims, 1)
assert "'for_body: loop" not in t, "an unconditional for_body loop means the" \
    " normalizer label promotion regressed"
assert "StrawKind::Source" in t, "source dispatch arm missing"
p.write_text(t)
print("post-steps applied")
PY
cp cpp/extracted/blwstraw/blwstraw.raw.rs rust/cnc_blwstraw/generated/blwstraw.raw.rs
rm -f cpp/extracted/blwstraw/compile_commands.json cpp/extracted/blwstraw/blwstraw.raw.rs
echo "done"
