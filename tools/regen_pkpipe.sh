#!/usr/bin/env bash
# Re-translate cpp/extracted/pk's pipe half (`PKPipe`). Closure: pkpipe.cpp,
# pk.cpp, mp.cpp (the long-precision engine), blowfish.cpp, blowpipe.cpp,
# rndstraw.cpp, random.cpp, sha.cpp, pipe.cpp, straw.cpp.
#
# The pipe half of the exchange is the mirror image of `cnc_pkstraw`: data is
# pushed through, the first bytes carry the RSA-wrapped blowfish key, and after
# the exchange the blowfish pipe takes over. Everything the straw closure
# taught applies -- the Win32 `digit` pin, the aligned base prefix, the
# overlapping `memmove` -- with `Pipe` as the base instead of `Straw`, so this
# script asserts the same post-steps against `Pipe`.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-/tmp/opencode/cpp2rust/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

cd cpp/extracted/pk
python3 "$root/tools/prepare_pk_digits.py" .
python3 - <<'PY'
import json, os

def args(file):
    return [
        "clang", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
        "-DTRUE_FALSE_DEFINED", "-DNDEBUG", "-I.", "-c", file, "-o", file + ".o",
    ]

files = ["pkpipe.cpp", "pk.cpp", "mp.cpp", "blowfish.cpp", "blowpipe.cpp",
         "rndstraw.cpp", "random.cpp", "sha.cpp", "pipe.cpp", "straw.cpp"]
json.dump(
    [{"directory": os.getcwd(), "file": f, "arguments": args(f)} for f in files],
    open("compile_commands.json", "w"), indent=1,
)
PY
rm -f pkpipe.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o pkpipe.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/pk/pkpipe.raw.rs /tmp/cnc_pkpipe.1.rs
python3 tools/patch_sha_output.py /tmp/cnc_pkpipe.1.rs /tmp/cnc_pkpipe.2.rs
# The PK pipe, the blowfish pipe it embeds, and the random straw the encrypting
# side draws its key from each call the base's method; without the rewrite the
# call recurses into the derived method.
python3 tools/patch_pipe_inherited.py /tmp/cnc_pkpipe.2.rs /tmp/cnc_pkpipe.3.rs Pipe:PKPipe
python3 tools/patch_pipe_inherited.py /tmp/cnc_pkpipe.3.rs /tmp/cnc_pkpipe.4.rs Pipe:BlowPipe
python3 tools/patch_pipe_inherited.py /tmp/cnc_pkpipe.4.rs /tmp/cnc_pkpipe.5.rs Straw:RandomStraw
python3 tools/patch_pipe_dispatch.py /tmp/cnc_pkpipe.5.rs /tmp/cnc_pkpipe.6.rs "Pipe:PKPipe,BlowPipe" --methods Put
python3 tools/patch_pkpipe_output.py /tmp/cnc_pkpipe.6.rs /tmp/cnc_pkpipe.7.rs
cp /tmp/cnc_pkpipe.7.rs rust/cnc_pkpipe/src/generated.rs
cp cpp/extracted/pk/pkpipe.raw.rs rust/cnc_pkpipe/generated/pkpipe.raw.rs
rm -f cpp/extracted/pk/compile_commands.json cpp/extracted/pk/pkpipe.raw.rs
echo "done"