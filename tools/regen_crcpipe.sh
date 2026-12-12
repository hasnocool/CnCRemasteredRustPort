#!/usr/bin/env bash
# Re-translate cpp/extracted/crcpipe (CRCPipe) and regenerate the checked-in
# Rust sources. The closure is three translation units: crcpipe.cpp, crc.cpp
# (the engine CRCPipe owns) and pipe.cpp (the base class it derives from).
#
# Note the two post-steps that are NOT normaliser work and must be re-applied:
# the patch_crc_output.py fixes from the CRC slice, and the two manual
# corrections recorded below. Both are asserted.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"
cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

cd cpp/extracted/crcpipe
python3 - <<'PY'
import json, os

def args(file):
    return [
        "clang", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
        "-DTRUE_FALSE_DEFINED", "-I.", "-c", file, "-o", file + ".o",
    ]

files = ["crcpipe.cpp", "crc.cpp", "pipe.cpp"]
json.dump(
    [{"directory": os.getcwd(), "file": f, "arguments": args(f)} for f in files],
    open("compile_commands.json", "w"),
    indent=1,
)
PY
find "$root/cpp/extracted/crcpipe" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"
rm -f crcpipe.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o crcpipe.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/crcpipe/crcpipe.raw.rs /tmp/cnc_crcpipe.norm.rs
# The CRC engine fix belongs to the CRC slice and applies here too.
python3 tools/patch_crc_output.py /tmp/cnc_crcpipe.norm.rs /tmp/cnc_crcpipe.patched.rs
python3 - <<'PY'
import pathlib
p = pathlib.Path("rust/cnc_crcpipe/src/generated.rs")
t = pathlib.Path("/tmp/cnc_crcpipe.patched.rs").read_text()
# 1. Pipe::Put must be called on the base, not the derived override.
old = "        return (unsafe { self.Put(source, slen) });"
new = """        let chain: &mut Pipe = unsafe { &mut *std::ptr::from_mut(self).cast::<Pipe>() };
        return (unsafe { Pipe::Put(chain, source, slen) });"""
assert old in t, "inherited Put call not found"
t = t.replace(old, new, 1)
# 2. Private-method shims for the crate wrapper.
shims = '''    pub unsafe fn put_from_shim(this: *mut Self, next: *mut Self) {
        let chain: &mut Pipe = unsafe { &mut *this.cast::<Pipe>() };
        let other: *mut Pipe = if next.is_null() {
            std::ptr::null_mut()
        } else {
            next.cast::<Pipe>()
        };
        Pipe::Put_To_5(chain, other)
    }
    pub unsafe fn put_shim(this: &mut Self, source: *const c_void, slen: i32) -> i32 {
        Self::Put(this, source, slen)
    }
    pub unsafe fn result_shim(this: &Self) -> i32 {
        Self::Result(this as *const Self as *mut Self)
    }
'''
t = t.replace("impl CRCPipe {", "impl CRCPipe {" + shims, 1)
p.write_text(t)
print("post-steps applied")
PY
cp cpp/extracted/crcpipe/crcpipe.raw.rs rust/cnc_crcpipe/generated/crcpipe.raw.rs
rm -f cpp/extracted/crcpipe/compile_commands.json cpp/extracted/crcpipe/crcpipe.raw.rs
echo "done"
