#!/usr/bin/env bash
# Re-translate cpp/extracted/b64straw (Base64Straw). Closure: b64straw.cpp,
# base64.cpp (the codec it drives) and straw.cpp (its base class).
#
# Two manual post-steps are asserted: qualify the inherited Straw::Get call, and
# add the private-method shims the crate wrapper uses.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"
cpp2rust="${CPP2RUST:-/tmp/opencode/cpp2rust/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

cd cpp/extracted/b64straw
python3 - <<'PY'
import json, os

def args(file):
    return [
        "clang", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
        "-DTRUE_FALSE_DEFINED", "-I.", "-c", file, "-o", file + ".o",
    ]

files = ["b64straw.cpp", "base64.cpp", "straw.cpp"]
json.dump(
    [{"directory": os.getcwd(), "file": f, "arguments": args(f)} for f in files],
    open("compile_commands.json", "w"),
    indent=1,
)
PY
rm -f b64straw.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o b64straw.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/b64straw/b64straw.raw.rs rust/cnc_b64straw/src/generated.rs
python3 - <<'PY'
import pathlib
p = pathlib.Path("rust/cnc_b64straw/src/generated.rs")
t = p.read_text()
old = "            let incount: i32 = (unsafe { self.Get((from as *mut c_void), fromsize) });"
new = """            let chain: &mut Straw = unsafe { &mut *std::ptr::from_mut(self).cast::<Straw>() };
            let incount: i32 = (unsafe { Straw::Get(chain, (from as *mut c_void), fromsize) });"""
assert old in t, "inherited Straw::Get call not found"
t = t.replace(old, new, 1)
shims = '''    pub unsafe fn get_shim(this: &mut Self, source: *mut c_void, slen: i32) -> i32 {
        Self::Get(this, source, slen)
    }
    pub unsafe fn get_from_shim(this: *mut Self, next: *mut Self) {
        let chain: &mut Straw = unsafe { &mut *this.cast::<Straw>() };
        let other: *mut Straw = if next.is_null() {
            std::ptr::null_mut()
        } else {
            next.cast::<Straw>()
        };
        Straw::Get_From_3(chain, other)
    }
'''
t = t.replace("impl Base64Straw {", "impl Base64Straw {" + shims, 1)
p.write_text(t)
print("post-steps applied")
PY
cp cpp/extracted/b64straw/b64straw.raw.rs rust/cnc_b64straw/generated/b64straw.raw.rs
rm -f cpp/extracted/b64straw/compile_commands.json cpp/extracted/b64straw/b64straw.raw.rs
echo "done"
