#!/usr/bin/env bash
# Re-translate cpp/extracted/shastraw (SHAStraw). Closure: shastraw.cpp,
# sha.cpp (the SHA engine it drives) and straw.cpp (its base class).
#
# Five post-steps are asserted, in this order:
#   1. normalize_cpp2rust.py        -- generic cpp2rust fixes
#   2. patch_pipe_inherited.py      -- base-qualified calls hit the base impl
#   3. patch_pipe_dispatch.py       -- Get dispatch through the chain
#   4. hand assembly                -- base impl brace, `}}` collapse, source
#                                      fixture shims
#   5. a zero-goto assertion (the sha engine is a plain loop)
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"
cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

cd cpp/extracted/shastraw
python3 - <<'PY'
import json, os

def args(file):
    return [
        "clang", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
        "-DTRUE_FALSE_DEFINED", "-I.", "-c", file, "-o", file + ".o",
    ]

files = ["shastraw.cpp", "sha.cpp", "straw.cpp"]
json.dump(
    [{"directory": os.getcwd(), "file": f, "arguments": args(f)} for f in files],
    open("compile_commands.json", "w"), indent=1,
)
PY
find "$root/cpp/extracted/shastraw" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"
rm -f shastraw.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o shastraw.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/shastraw/shastraw.raw.rs /tmp/cnc_shastraw.1.rs
python3 tools/patch_sha_output.py /tmp/cnc_shastraw.1.rs /tmp/cnc_shastraw.1s.rs
mv /tmp/cnc_shastraw.1s.rs /tmp/cnc_shastraw.1.rs
python3 tools/patch_pipe_inherited.py /tmp/cnc_shastraw.1.rs /tmp/cnc_shastraw.2.rs Straw:SHAStraw
python3 tools/patch_pipe_dispatch.py /tmp/cnc_shastraw.2.rs /tmp/cnc_shastraw.3.rs "Straw:SHAStraw" --methods Get
python3 - <<'PY'
import pathlib, re
p = pathlib.Path("rust/cnc_shastraw/src/generated.rs")
t = pathlib.Path("/tmp/cnc_shastraw.3.rs").read_text()

# Step 3 splices the base impl body without its braces; restore the open one.
t, n = re.subn(r"impl Straw\s*\n(\s*pub unsafe fn Get_From)",
               "impl Straw {\n\\1", t, count=1)
assert n == 1, "base impl brace not restored"

# cpp2rust collapses the last two braces of the base impl onto one line.
t, n = re.subn(r"(return\s*\(\s*0\s*\)\s*;)\s*\n\s*\}\}",
               r"\1\n}\n}", t, count=1)
assert n == 1, "base impl closing braces not split"

# A SHAStraw is a terminator: nothing chains behind it, so the dispatch
# keeps only the Straw and SHAStraw arms and the struct needs no Source
# field.

t = re.sub(r"(&raw )const \(\(\*this\)\.SHA([,)])", r"\1mut \2", t)

t = re.sub(r"(&raw )const (\(\*this\)\.SHA[,)])", r"\1mut \2", t)

# The source fixture: a `Source` pointer in the base, so the harness's data
# source can dispatch from the chain.
t = t.replace("""    pub Kind: StrawKind,
}
impl Straw {""", """    pub Kind: StrawKind,
    /// A source straw's `SourceState`; null for every other segment.
    pub Source: *mut c_void,
}
impl Straw {""", 1)
t, n = re.subn(r"(pub enum StrawKind \{[^}]*SHAStraw = 1,)(\s*\})",
               r"\1\n    Source = 2,\2", t, count=1)
assert n == 1, "Source variant not added"
t = t.replace(
    "StrawKind::SHAStraw => SHAStraw::Get_shim(&mut *(p as *mut SHAStraw), source, length),",
    "StrawKind::SHAStraw => SHAStraw::Get_shim(&mut *(p as *mut SHAStraw), source, length),\n"
    "            StrawKind::Source => crate::source_get(p, source, length),", 1)

shims = """
// ---------------------------------------------------------------------------
// Hand assembly: the shims the dispatcher and the wrapper need. The generated
// `Get` is private to this module, so the shims live here where the visibility
// reaches; `SHAStraw` owns no heap, so there is no destructor to restore.
// ---------------------------------------------------------------------------

impl Straw {
    /// `Straw::Get_From` through the base prefix (`Straw::Get_From_4`).
    pub unsafe fn get_from_shim(this: *mut Self, next: *mut Straw) {
        Straw::Get_From_4(this, next)
    }
}

impl SHAStraw {
    /// The dispatcher's entry into the derived `Get`, held in an `UnsafeCell`
    /// at the wrapper: `SHAStraw::Result` is a C++ const method that caches
    /// into the engine, and a `*mut` derived from `&self` is undefined
    /// behaviour that miscompiles in release builds (the documented
    /// `cnc_sha` lesson).
    pub unsafe fn Get_shim(this: *mut Self, source: *mut c_void, length: i32) -> i32 {
        SHAStraw::Get(&mut *this, source, length)
    }

    /// The constructor: `SHAStraw(void) {}` initialises its `SHAEngine`
    /// member, whose default constructor is `Init()` (the SHA accumulator).
    /// cpp2rust drops that, and a zeroed accumulator hashes wrong.
    pub unsafe fn construct(this: &mut Self) {
        SHAEngine::Init(&raw mut (*this).SHA);
    }
}
"""
t = t.rstrip() + "\n" + shims
assert "StrawKind::Source" in t, "source dispatch arm missing"
assert "goto!" not in t, "goto lowering reintroduced"
p.write_text(t)
print("post-steps applied")
PY
cd "$root"
cp cpp/extracted/shastraw/shastraw.raw.rs rust/cnc_shastraw/generated/shastraw.raw.rs
rm -f cpp/extracted/shastraw/compile_commands.json cpp/extracted/shastraw/shastraw.raw.rs
echo "done"
