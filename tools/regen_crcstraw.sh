#!/usr/bin/env bash
# Re-translate cpp/extracted/crcstraw (CRCStraw) and regenerate the checked-in
# Rust sources. The closure is three translation units: crcstraw.cpp, crc.cpp
# (the engine CRCStraw owns) and straw.cpp (the base class it derives from).
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"
cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

cd cpp/extracted/crcstraw
python3 - <<'PY'
import json, os

def args(file):
    return [
        "clang", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
        "-DTRUE_FALSE_DEFINED", "-I.", "-c", file, "-o", file + ".o",
    ]

files = ["crcstraw.cpp", "crc.cpp", "straw.cpp"]
json.dump(
    [{"directory": os.getcwd(), "file": f, "arguments": args(f)} for f in files],
    open("compile_commands.json", "w"),
    indent=1,
)
PY
find "$root/cpp/extracted/crcstraw" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"
rm -f crcstraw.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o crcstraw.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/crcstraw/crcstraw.raw.rs /tmp/cnc_crcstraw.1.rs
python3 tools/patch_pipe_inherited.py /tmp/cnc_crcstraw.1.rs /tmp/cnc_crcstraw.2.rs Straw:CRCStraw
python3 tools/patch_pipe_dispatch.py /tmp/cnc_crcstraw.2.rs /tmp/cnc_crcstraw.3.rs "Straw:CRCStraw" --methods Get
python3 - <<'PY'
import pathlib
import re
p = pathlib.Path("rust/cnc_crcstraw/src/generated.rs")
t = pathlib.Path("/tmp/cnc_crcstraw.3.rs").read_text()
t, n = re.subn(r"impl Straw\s*\n(\s*pub unsafe fn Get_From_4)",
               "impl Straw {\n\\1", t, count=1)
assert n == 1, "base impl brace not restored"
# Private-method shims for the crate wrapper. `get_from_shim` links on the
# base prefix, which is what `Straw::Get_From` does in C++, and takes the
# derived type on both sides so the wrapper need not know about `Straw`.
# `set_kind_shim` is emitted by patch_pipe_dispatch, which falls back to it
# because CRCStraw has no `construct` to write the tag into. The dispatcher calls
# `Get_shim`, so the name here has to match that convention.
shims = '''    pub unsafe fn get_from_shim(this: *mut Self, next: *mut Self) {
        let chain: &mut Straw = unsafe { &mut *this.cast::<Straw>() };
        let other: *mut Straw = if next.is_null() {
            std::ptr::null_mut()
        } else {
            next.cast::<Straw>()
        };
        Straw::Get_From_3(chain, other)
    }
    pub unsafe fn Get_shim(this: &mut Self, source: *mut c_void, slen: i32) -> i32 {
        Self::Get(this, source, slen)
    }
    pub unsafe fn result_shim(this: &Self) -> i32 {
        Self::Result(this as *const Self as *mut Self)
    }
'''
t = t.replace("impl CRCStraw {", "impl CRCStraw {" + shims, 1)
# The inherited `Straw::Get` call must be qualified, or after the base fields
# are hoisted it resolves to the derived override and the module recurses into
# itself until the stack overflows. `patch_pipe_inherited` has already done
# this by the time we get here, so assert the *fixed* form is present rather
# than rewriting it a second time.
assert "Straw::Get(&mut *chain, source, slen)" in t, \
    "inherited call rewrite lost -- patch_pipe_inherited must run first"
p.write_text(t)
print("post-steps applied")
PY
cp cpp/extracted/crcstraw/crcstraw.raw.rs rust/cnc_crcstraw/generated/crcstraw.raw.rs
rm -f cpp/extracted/crcstraw/compile_commands.json cpp/extracted/crcstraw/crcstraw.raw.rs
echo "done"
