#!/usr/bin/env bash
# Re-translate cpp/extracted/mixfile (`MixFileClass`, the MIX archive reader).
#
# Closure: mixfile.cpp, the stream layer it reads through (straw.cpp, buff.cpp,
# sha.cpp, shastraw.cpp, crc.cpp, blowfish.cpp, blwstraw.cpp, rndstraw.cpp,
# random.cpp), the public-key machinery it decrypts encrypted headers with
# (pkstraw.cpp, pk.cpp, mp.cpp, int.cpp), the POSIX stub headers
# (mixfilestub.h, mixfileglobals.h) and win32shim.cpp. The closure is trimmed to
# what mixfile.cpp actually reaches: the `base64`/`xstraw`/`xpipe`/`pipe`/`fixed`
# segments are not in its include graph, so they are not translated with it.
#
# `tools/prepare_mixfile.py` runs first and asserts the whole extraction is
# still prepared (the umbrella gone, the flags masked, Win32 `long` pinned in the
# module *and* in the crc/random/sha/mp/blowfish sources the closure carries).
#
# Five post-steps, each asserted:
#   1. normalize_cpp2rust.py        -- generic cpp2rust fixes
#   2. patch_pipe_inherited.py      -- once per segment that calls the base's
#                                      `Get`: PKStraw, SHAStraw and BlowStraw.
#                                      Without it each one recurses.
#   3. patch_sha_output.py          -- the digest's 32-bit arithmetic, the
#                                      `_rotl` template instantiations the
#                                      `long` pin collapsed onto one name, and
#                                      the placement-new `Init`
#   4. patch_pipe_dispatch.py       -- Get dispatch through the straw chain, so
#                                      the FileStub/SHA/PK segments' overrides
#                                      actually run (cpp2rust leaves the base's
#                                      static call in place)
#   5. patch_mixfile_output.py      -- the closure-specific assembly: the base
#                                      impl's braces, the dispatch shims, the
#                                      node's hoisted fields, the in-place list
#                                      sentinels, the prefix casts, the chain
#                                      surgery, `CryptRandom`, the digest's
#                                      const_cast and the libc mapping
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_mixfile.py" cpp/extracted/mixfile
find "$root/cpp/extracted/mixfile" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"

cd cpp/extracted/mixfile
python3 - "$root" <<'PY'
import json, os, sys

root = sys.argv[1]

def args(file):
    return [
        "clang", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
        "-DTRUE_FALSE_DEFINED", "-I.",
        "-isystem", os.path.join(root, "cpp", "win32shim"),
        "-c", file, "-o", file + ".o",
    ]

# win32shim.cpp is deliberately *not* in the list: it is the POSIX
# implementation of the shim's `<io.h>`/`<direct.h>`, and no module in this
# closure calls any of it -- the archive is read through `FileStub`'s
# `fopen`/`fread`. Translating it would drag the whole DOS file API into the
# crate for nothing.
files = ["mixfile.cpp", "buff.cpp", "crc.cpp", "random.cpp", "rndstraw.cpp",
         "blowfish.cpp", "blwstraw.cpp", "pk.cpp", "pkstraw.cpp", "mp.cpp",
         "int.cpp", "sha.cpp", "shastraw.cpp", "straw.cpp"]
json.dump(
    [{"directory": os.getcwd(), "file": f, "arguments": args(f)} for f in files],
    open("compile_commands.json", "w"), indent=1,
)
PY
rm -f mixfile.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o mixfile.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/mixfile/mixfile.raw.rs /tmp/cnc_mixfile.1.rs --hierarchy cpp/extracted/mixfile/hierarchy.json
python3 tools/patch_sha_output.py /tmp/cnc_mixfile.1.rs /tmp/cnc_mixfile.2.rs
python3 tools/patch_pipe_inherited.py /tmp/cnc_mixfile.2.rs /tmp/cnc_mixfile.3.rs Straw:PKStraw
python3 tools/patch_pipe_inherited.py /tmp/cnc_mixfile.3.rs /tmp/cnc_mixfile.4.rs Straw:SHAStraw
python3 tools/patch_pipe_inherited.py /tmp/cnc_mixfile.4.rs /tmp/cnc_mixfile.5.rs Straw:BlowStraw
python3 tools/patch_pipe_dispatch.py /tmp/cnc_mixfile.5.rs /tmp/cnc_mixfile.6.rs \
    "Straw:FileStubStraw,PKStraw,SHAStraw" --methods Get
python3 tools/patch_mixfile_output.py /tmp/cnc_mixfile.6.rs /tmp/cnc_mixfile.7.rs
cp /tmp/cnc_mixfile.7.rs rust/cnc_mixfile/src/generated.rs
cp cpp/extracted/mixfile/mixfile.raw.rs rust/cnc_mixfile/generated/mixfile.raw.rs
rm -f cpp/extracted/mixfile/compile_commands.json cpp/extracted/mixfile/mixfile.raw.rs
echo "done"