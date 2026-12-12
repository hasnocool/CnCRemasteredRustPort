#!/usr/bin/env bash
# Re-translate cpp/extracted/lzwstraw (LZWStraw). Closure: lzwstraw.cpp,
# lzw.cpp (the LZW engine it drives) and straw.cpp (its base class).
#
# Five post-steps are asserted, in this order:
#   1. normalize_cpp2rust.py        -- generic cpp2rust fixes
#   2. patch_pipe_inherited.py      -- base-qualified calls hit the base impl
#   3. patch_pipe_dispatch.py       -- Get dispatch through the chain
#   4. hand assembly                -- base impl brace, `}}` collapse, source
#                                      fixture shims
#   5. a zero-goto assertion (the lzw.cpp engine is table-driven with no gotos)
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"
cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

cd cpp/extracted/lzwstraw
python3 - <<'PY'
import json, os

def args(file):
    return [
        "clang", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
        "-DTRUE_FALSE_DEFINED", "-I.", "-c", file, "-o", file + ".o",
    ]

files = ["lzwstraw.cpp", "lzw.cpp", "buff.cpp", "xstraw.cpp", "xpipe.cpp", "straw.cpp", "pipe.cpp"]
json.dump(
    [{"directory": os.getcwd(), "file": f, "arguments": args(f)} for f in files],
    open("compile_commands.json", "w"), indent=1,
)
PY
find "$root/cpp/extracted/lzwstraw" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"
rm -f lzwstraw.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o lzwstraw.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/lzwstraw/lzwstraw.raw.rs /tmp/cnc_lzwstraw.1.rs
python3 tools/patch_pipe_inherited.py /tmp/cnc_lzwstraw.1.rs /tmp/cnc_lzwstraw.2.rs Straw:LZWStraw
python3 tools/patch_pipe_dispatch.py /tmp/cnc_lzwstraw.2.rs /tmp/cnc_lzwstraw.3.rs "Straw:LZWStraw" --methods Get
python3 - <<'PY'
import pathlib, re
p = pathlib.Path("rust/cnc_lzwstraw/src/generated.rs")
t = pathlib.Path("/tmp/cnc_lzwstraw.3.rs").read_text()

# Step 3 splices the base impl body without its braces; restore the open one.
t, n = re.subn(r"impl Straw\s*\n(\s*pub unsafe fn Get_From)",
               "impl Straw {\n\\1", t, count=1)
assert n == 1, "base impl brace not restored"

# cpp2rust collapses the last two braces of the base impl onto one line.
t, n = re.subn(r"(return\s*\(\s*0\s*\)\s*;)\s*\n\s*\}\}",
               r"\1\n}\n}", t, count=1)
assert n == 1, "base impl closing braces not split"

# The source fixture field: a `Source` pointer in the base, so the chain
# dispatch can pull from the harness's data source.
t = t.replace("""    pub Kind: StrawKind,
}
impl Straw {""", """    pub Kind: StrawKind,
    /// A source straw's `SourceState`; null for every other segment.
    pub Source: *mut c_void,
}
impl Straw {""", 1)
lines = t.split("\n")
i = next(j for j, l in enumerate(lines) if j > 20 and l.strip() == "pub Kind: StrawKind,")
lines.insert(i + 1, "    /// A source straw's `SourceState`; null for every other segment.")
lines.insert(i + 2, "    pub Source: *mut c_void,")
t = "\n".join(lines)
t, n = re.subn(r"(pub enum StrawKind \{[^}]*LZWStraw = 1,)(\s*\})",
               r"\1\n    Source = 2,\2", t, count=1)
assert n == 1, "Source variant not added"
t = t.replace(
    "StrawKind::LZWStraw => LZWStraw::Get_shim(&mut *(p as *mut LZWStraw), source, length),",
    "StrawKind::LZWStraw => LZWStraw::Get_shim(&mut *(p as *mut LZWStraw), source, length),\n"
    "            StrawKind::Source => crate::source_get(p, source, length),", 1)
shims = """
// ---------------------------------------------------------------------------
// Hand assembly: the shims the dispatcher and the wrapper need.
// ---------------------------------------------------------------------------

impl Straw {
    /// `Straw::Get_From` through the base prefix (`Straw::Get_From_4`).
    pub unsafe fn get_from_shim(this: *mut Self, next: *mut Straw) {
        Straw::Get_From_4(this, next)
    }
}

impl LZWStraw {
    /// The dispatcher's entry into the derived `Get`.
    pub unsafe fn Get_shim(this: &mut Self, source: *mut c_void, length: i32) -> i32 {
        LZWStraw::Get(this, source, length)
    }

    /// `~LZWStraw`: frees the staging buffers the constructor allocated.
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
assert "StrawKind::Source" in t, "source dispatch arm missing"

assert "goto!" not in t, "goto lowering reintroduced -- state machine regressed"
p.write_text(t)
print("post-steps applied")
PY
cp cpp/extracted/lzwstraw/lzwstraw.raw.rs rust/cnc_lzwstraw/generated/lzwstraw.raw.rs
rm -f cpp/extracted/lzwstraw/compile_commands.json cpp/extracted/lzwstraw/lzwstraw.raw.rs
echo "done"
