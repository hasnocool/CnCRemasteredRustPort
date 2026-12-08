#!/usr/bin/env bash
# Re-translate cpp/extracted/pk (`PKStraw` + `PKey`). Closure: pkstraw.cpp,
# pk.cpp, mp.cpp (the long-precision engine), blowfish.cpp, sha.cpp,
# rndstraw.cpp, random.cpp, blwstraw.cpp, straw.cpp.
#
# Six post-steps are asserted, in this order:
#   1. prepare_pk_digits.py       -- pin the Win32 widths this closure needs
#                                      (`digit` and the blowfish tables are
#                                      `unsigned long`, which is 64 bits on
#                                      x86_64 Linux and 32 bits on the Win32
#                                      target the original runs on)
#   2. normalize_cpp2rust.py      -- generic cpp2rust fixes
#   3. patch_sha_output.py        -- the SHA engine this closure also carries
#   4. patch_pipe_inherited.py    -- inherited calls must hit the base impl
#   5. patch_pipe_dispatch.py     -- Get dispatch through the chain
#   6. patch_pkstraw_output.py    -- the closure-specific gaps, all asserted
#
# Step 6 covers, with assertions:
#   * the base impl's braces, which step 5 drops, and the dispatcher's derived
#     entry point (`PKStraw::Get_shim`);
#   * `Int::Error`, a `static int` declared in int.h that no translation unit
#     in the project defines -- cpp2rust lowers every reference to a
#     `LazyCell` and emits no definition;
#   * the base-prefix casts the chain surgery needs (`PKStraw` embeds a
#     `BlowStraw` member, and both objects chain through the base prefix);
#   * the `Source` stub segment, the C ABI-callable method set, and the
#     `destroy_shim` that reclaims the blowfish engine `Key` leaks.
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

files = ["pkstraw.cpp", "pk.cpp", "mp.cpp", "blowfish.cpp", "sha.cpp",
         "rndstraw.cpp", "blwstraw.cpp", "random.cpp", "straw.cpp"]
json.dump(
    [{"directory": os.getcwd(), "file": f, "arguments": args(f)} for f in files],
    open("compile_commands.json", "w"), indent=1,
)
PY
rm -f pkstraw.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o pkstraw.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/pk/pkstraw.raw.rs /tmp/cnc_pkstraw.1.rs
python3 tools/patch_sha_output.py /tmp/cnc_pkstraw.1.rs /tmp/cnc_pkstraw.2.rs
# Three segments in this closure call the base's `Get`: the PK straw itself, the
# blowfish straw it embeds, and the random straw the encryption side draws from.
# Each of those calls must be rewritten onto the base impl, or it recurses.
python3 tools/patch_pipe_inherited.py /tmp/cnc_pkstraw.2.rs /tmp/cnc_pkstraw.3.rs Straw:PKStraw
python3 tools/patch_pipe_inherited.py /tmp/cnc_pkstraw.3.rs /tmp/cnc_pkstraw.4.rs Straw:BlowStraw
python3 tools/patch_pipe_inherited.py /tmp/cnc_pkstraw.4.rs /tmp/cnc_pkstraw.5.rs Straw:RandomStraw
python3 tools/patch_pipe_dispatch.py /tmp/cnc_pkstraw.5.rs /tmp/cnc_pkstraw.6.rs "Straw:PKStraw" --methods Get
python3 tools/patch_pkstraw_output.py /tmp/cnc_pkstraw.6.rs /tmp/cnc_pkstraw.7.rs
cp /tmp/cnc_pkstraw.7.rs rust/cnc_pkstraw/src/generated.rs
cp cpp/extracted/pk/pkstraw.raw.rs rust/cnc_pkstraw/generated/pkstraw.raw.rs
rm -f cpp/extracted/pk/compile_commands.json cpp/extracted/pk/pkstraw.raw.rs
echo "done"