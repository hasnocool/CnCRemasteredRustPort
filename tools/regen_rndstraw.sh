#!/usr/bin/env bash
# Re-translate cpp/extracted/rndstraw (RandomStraw). Closure: rndstraw.cpp,
# sha.cpp (the SHA engine it drives) and straw.cpp (its base class).
#
# Five post-steps are asserted, in this order:
#   1. normalize_cpp2rust.py        -- generic cpp2rust fixes
#   2. patch_pipe_inherited.py      -- base-qualified calls hit the base impl
#   3. patch_pipe_dispatch.py       -- Get dispatch through the chain
#   4. hand assembly                -- base impl brace, `}}` collapse, source
#                                      fixture shims
#   5. a zero-goto assertion (the lzo1x_d closure is the state-machine rewrite)
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"
cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

cd cpp/extracted/rndstraw
python3 - <<'PY'
import json, os

def args(file):
    return [
        "clang", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
        "-DTRUE_FALSE_DEFINED", "-I.", "-c", file, "-o", file + ".o",
    ]

files = ["rndstraw.cpp", "random.cpp", "sha.cpp", "straw.cpp"]
json.dump(
    [{"directory": os.getcwd(), "file": f, "arguments": args(f)} for f in files],
    open("compile_commands.json", "w"), indent=1,
)
PY
find "$root/cpp/extracted/rndstraw" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"
rm -f rndstraw.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o rndstraw.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/rndstraw/rndstraw.raw.rs /tmp/cnc_rndstraw.1.rs
python3 tools/patch_sha_output.py /tmp/cnc_rndstraw.1.rs /tmp/cnc_rndstraw.1s.rs
mv /tmp/cnc_rndstraw.1s.rs /tmp/cnc_rndstraw.1.rs
python3 tools/patch_pipe_inherited.py /tmp/cnc_rndstraw.1.rs /tmp/cnc_rndstraw.2.rs Straw:RandomStraw
python3 tools/patch_pipe_dispatch.py /tmp/cnc_rndstraw.2.rs /tmp/cnc_rndstraw.3.rs "Straw:RandomStraw" --methods Get
python3 - <<'PY'
import pathlib, re
p = pathlib.Path("rust/cnc_rndstraw/src/generated.rs")
t = pathlib.Path("/tmp/cnc_rndstraw.3.rs").read_text()

# Step 3 splices the base impl body without its braces; restore the open one.
t, n = re.subn(r"impl Straw\s*\n(\s*pub unsafe fn Get_From)",
               "impl Straw {\n\\1", t, count=1)
assert n == 1, "base impl brace not restored"

# cpp2rust collapses the last two braces of the base impl onto one line.
t, n = re.subn(r"(return\s*\(\s*0\s*\)\s*;)\s*\n\s*\}\}",
               r"\1\n}\n}", t, count=1)
assert n == 1, "base impl closing braces not split"

# A RandomStraw is a terminator: nothing chains behind it, so the dispatch
# keeps only the Straw and RandomStraw arms and the struct needs no Source
# field.

shims = """
// ---------------------------------------------------------------------------
// Hand assembly: the shims the dispatcher and the wrapper need. The generated
// `Get` is private to this module, so the shims live here where the visibility
// reaches; `RandomStraw` owns no heap, so there is no destructor to restore.
// ---------------------------------------------------------------------------

impl Straw {
    /// `Straw::Get_From` through the base prefix (`Straw::Get_From_4`).
    pub unsafe fn get_from_shim(this: *mut Self, next: *mut Straw) {
        Straw::Get_From_4(this, next)
    }
}

impl RandomStraw {
    /// The dispatcher's entry into the derived `Get`.
    pub unsafe fn Get_shim(this: &mut Self, source: *mut c_void, length: i32) -> i32 {
        RandomStraw::Get(this, source, length)
    }

    /// A view of the shuffled seed buffer, for the wrapper's `seed_buffer`.
    pub unsafe fn Random_access(this: &Self) -> *const u8 {
        (&raw const (*this).Random[0]) as *const RandomClass as *const u8
    }
}
"""
t = t.rstrip() + "\n" + shims
assert "goto!" not in t, "goto lowering reintroduced -- state machine regressed"
p.write_text(t)
print("post-steps applied")
PY
cp cpp/extracted/rndstraw/rndstraw.raw.rs rust/cnc_rndstraw/generated/rndstraw.raw.rs
rm -f cpp/extracted/rndstraw/compile_commands.json cpp/extracted/rndstraw/rndstraw.raw.rs
echo "done"
