#!/usr/bin/env bash
# Re-translate cpp/extracted/b64pipe (Base64Pipe). Closure: b64pipe.cpp,
# base64.cpp (the codec it drives) and pipe.cpp (its base class).
#
# Four post-steps are asserted, in this order:
#   1. normalize_cpp2rust.py        -- generic cpp2rust fixes
#   2. patch_pipe_inherited.py      -- inherited calls must hit the base impl
#   3. patch_pipe_dispatch.py       -- dynamic dispatch through the chain
#   4. hand assembly                -- the `impl Pipe {` brace and the shims
# Steps 2 and 3 are the ones that make this module *correct* rather than merely
# compiling: without them the chain runs the base implementation silently.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"
cpp2rust="${CPP2RUST:-/tmp/opencode/cpp2rust/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

cd cpp/extracted/b64pipe
python3 - <<'PY'
import json, os

def args(file):
    return [
        "clang", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
        "-DTRUE_FALSE_DEFINED", "-I.", "-c", file, "-o", file + ".o",
    ]

files = ["b64pipe.cpp", "base64.cpp", "pipe.cpp"]
json.dump(
    [{"directory": os.getcwd(), "file": f, "arguments": args(f)} for f in files],
    open("compile_commands.json", "w"),
    indent=1,
)
PY
rm -f b64pipe.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o b64pipe.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/b64pipe/b64pipe.raw.rs /tmp/cnc_b64pipe.1.rs
python3 tools/patch_pipe_inherited.py /tmp/cnc_b64pipe.1.rs /tmp/cnc_b64pipe.2.rs Pipe:Base64Pipe
python3 tools/patch_pipe_dispatch.py /tmp/cnc_b64pipe.2.rs /tmp/cnc_b64pipe.3.rs "Pipe:Base64Pipe" --methods Put,Flush
python3 - <<'PY'
import pathlib
import re
p = pathlib.Path("rust/cnc_b64pipe/src/generated.rs")
t = pathlib.Path("/tmp/cnc_b64pipe.3.rs").read_text()
# 4. cpp2rust drops the opening brace of the base impl when a field is added to
#    the struct above it, and the trailing close brace is not separated.
t, n = re.subn(r"impl Pipe\s*\n(\s*pub unsafe fn Put_To_6)",
               "impl Pipe {\n\\1", t, count=1)
assert n == 1, "base impl brace not restored"
t = t.replace("        return (0);\n    }}", "        return (0);\n    }\n}")
# 5. Private-method shims for the crate wrapper.
shims = '''    pub unsafe fn put_shim_link(this: *mut Self, next: *mut Self) {
        let chain: &mut Pipe = unsafe { &mut *this.cast::<Pipe>() };
        let other: *mut Pipe = if next.is_null() {
            std::ptr::null_mut()
        } else {
            next.cast::<Pipe>()
        };
        Pipe::Put_To_5(chain, other)
    }
    pub unsafe fn Put_shim(this: &mut Self, source: *const c_void, slen: i32) -> i32 {
        Self::Put(this, source, slen)
    }
    pub unsafe fn Flush_shim(this: &mut Self) -> i32 {
        Self::Flush(this)
    }
'''
t = t.replace("impl Base64Pipe {", "impl Base64Pipe {" + shims, 1)
assert "PipeKind::Base64Pipe" in t, "dispatch tag write missing"
assert "pipe_dispatch_Put" in t, "dispatch missing"
p.write_text(t)
print("post-steps applied")
PY
cp cpp/extracted/b64pipe/b64pipe.raw.rs rust/cnc_b64pipe/generated/b64pipe.raw.rs
rm -f cpp/extracted/b64pipe/compile_commands.json cpp/extracted/b64pipe/b64pipe.raw.rs
echo "done"
