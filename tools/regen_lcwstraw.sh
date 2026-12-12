#!/usr/bin/env bash
# Re-translate cpp/extracted/lcwstraw (LCWStraw). Closure: lcwstraw.cpp,
# lcw.cpp (the codec it drives) and straw.cpp (its base class).
#
# Six post-steps are asserted, in this order:
#   1. normalize_cpp2rust.py         -- generic cpp2rust fixes
#   2. patch_pipe_inherited.py       -- inherited calls must hit the base impl
#   3. patch_pipe_dispatch.py        -- dynamic dispatch through the chain
#   4. hand assembly                 -- base impl brace, Source field, Source
#                                       dispatch arm, private-method shims
#   5. src/lcw_comp.rs               -- the ASM compressor, ported
#
# Why step 5 is a separate file and not a patch: LCW_Comp lives in LCWCOMP.ASM.
# cpp2rust emits the call and leaves the symbol undefined, and the port is real
# logic, not a mechanical rewrite, so it is reviewed on its own terms. The
# harness verifies it by feeding its output to the *real* LCW_Uncomp and
# requiring the original bytes back.
#
# Two subtleties in that port are asserted in the tests and are worth naming
# here, because both are silent if you get them wrong:
#   * the short-run word stores the count byte first, then the offset's low
#     byte -- `xchg ah, al` before `stosw`;
#   * the run-length block's `dec edi` is unconditional, so a run that reaches
#     the end of the data loses one byte from both its length and its advance,
#     and that byte returns as a literal.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"
cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

cd cpp/extracted/lcwstraw
python3 - <<'PY'
import json, os

def args(file):
    return [
        "clang", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
        "-DTRUE_FALSE_DEFINED", "-I.", "-c", file, "-o", file + ".o",
    ]

files = ["lcwstraw.cpp", "lcw.cpp", "straw.cpp"]
json.dump(
    [{"directory": os.getcwd(), "file": f, "arguments": args(f)} for f in files],
    open("compile_commands.json", "w"),
    indent=1,
)
PY
find "$root/cpp/extracted/lcwstraw" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"
rm -f lcwstraw.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o lcwstraw.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/lcwstraw/lcwstraw.raw.rs /tmp/cnc_lcwstraw.1.rs
python3 tools/patch_pipe_inherited.py /tmp/cnc_lcwstraw.1.rs /tmp/cnc_lcwstraw.2.rs Straw:LCWStraw
python3 tools/patch_pipe_dispatch.py /tmp/cnc_lcwstraw.2.rs /tmp/cnc_lcwstraw.3.rs "Straw:LCWStraw" --methods Get
python3 - <<'PY'
import pathlib
import re
p = pathlib.Path("rust/cnc_lcwstraw/src/generated.rs")
t = pathlib.Path("/tmp/cnc_lcwstraw.3.rs").read_text()
# The dispatch splice leaves the base impl's opening brace behind, and the
# trailing whitespace on the `impl Straw` line varies, so the brace is restored
# by matching the code rather than the exact bytes.
t, n = re.subn(r"impl Straw\s*\n(\s*pub unsafe fn Get_From_4)",
               "impl Straw {\n\\1", t, count=1)
assert n == 1, "base impl brace not restored"
# The source fixture field lives in the base struct, right after its own
# dispatch tag: that is where the dispatcher (`StrawKind::Source`) reads the
# pointer from. Inserted by offset rather than by pattern, because cpp2rust's
# physical layout varies from run to run.
kind = t.index("pub Kind: StrawKind,")
end = t.index("\n", kind) + 1
t = (
    t[:end]
    + "    /// A source straw's `SourceState`; null for every other segment.\n"
    + "    pub Source: *mut c_void,\n"
    + t[end:]
)
assert t.count("pub Source: *mut c_void,") == 1, "source field added twice"
t = t.replace('''pub enum StrawKind {
    Straw = 0,
    LCWStraw = 1,
}''', '''pub enum StrawKind {
    Straw = 0,
    LCWStraw = 1,
    Source = 2,
}''', 1)
t = t.replace(
    '            StrawKind::LCWStraw => LCWStraw::Get_shim(&mut *(p as *mut LCWStraw), source, length),',
    '            StrawKind::LCWStraw => LCWStraw::Get_shim(&mut *(p as *mut LCWStraw), source, length),\n'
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
    pub unsafe fn destroy_shim(this: &mut Self) {
        Self::__destruct(this)
    }
    unsafe fn __destruct(this: &mut Self) {
        // cpp2rust lowered `new char[n]` to a leaked `Vec<c_char>` whose pointer
        // was taken with `as_mut_ptr()` and then `mem::forget`ed. Reclaiming it
        // means rebuilding that Vec with the same length and capacity, which is
        // `BlockSize + SafetyMargin`.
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
t = t.replace("impl LCWStraw {", "impl LCWStraw {" + shims, 1)
# LCW_Comp is defined in src/lcw_comp.rs under one stable name; alias whatever
# number cpp2rust picked for the call, and drop the extern declaration the
# normalizer emitted (it would shadow the definition).
comp_names = sorted(set(re.findall(r'\b(LCW_Comp_\d+)\s*\(', t)))
t = re.sub(r'extern "C" \{ pub fn LCW_Comp_\d+\([^)]*\) -> i32; \}\n', '', t)
aliases = "\n".join(f"pub use crate::lcw_comp::LCW_Comp_Port as {n};" for n in comp_names)
t = t.replace("pub unsafe fn __cpp2rust_init_globals() {",
              aliases + "\n\npub unsafe fn __cpp2rust_init_globals() {")
assert "'for_body: loop" not in t, "normalizer label promotion regressed"
assert "StrawKind::Source" in t, "source dispatch arm missing"
assert comp_names, "LCW_Comp call not found"
assert f"LCW_Comp_Port as {comp_names[0]}" in t, "compressor alias missing"
p.write_text(t)
print("post-steps applied; LCW_Comp aliases:", comp_names)
PY
cp cpp/extracted/lcwstraw/lcwstraw.raw.rs rust/cnc_lcwstraw/generated/lcwstraw.raw.rs
rm -f cpp/extracted/lcwstraw/compile_commands.json cpp/extracted/lcwstraw/lcwstraw.raw.rs
echo "done"
