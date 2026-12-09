#!/usr/bin/env bash
# Re-translate cpp/extracted/super (`SuperClass`).
#
# `SUPER.CPP` is one super weapon's charge state: the countdown timer, the
# animation stage built from what is left of it, the suspend and one-time
# flags, and the four EVA voices. The umbrella `function.h` is not what blocks
# it; the closure it reaches is five spellings, and `tools/prepare_super.py`
# routes the extraction at `superstub.h`, which carries exactly those:
#
#   * `FrameTimerClass` and the 32-bit `Frame` counter it reads;
#   * `CDTimerClass<T>`, narrowed to the countdown surface, with
#     `BasicTimerClass<T>`'s two reached fields flattened in and the shipped
#     bodies kept -- this avoids `FTIMER.H`'s genuine defect (a derived
#     template reaching its dependent base's `Started`/`Timer` unqualified)
#     rather than repairing the vendor header;
#   * `VoxType`, `fixed` (the three reached spellings, shipped arithmetic) and
#     `min`;
#   * `Speak`, as a declaration the recorder in `superstub.cpp` defines.
#
# `tools/patch_super_output.py` is the post-step: publish the state, make the
# private `Recharge` reachable, route the voice recorder onto the crate,
# restore the copy the shipped `operator *` makes (cpp2rust wrote through the
# `*const` it was handed), and restore the header's no-init default
# constructor.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-/tmp/opencode/cpp2rust/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_super.py" cpp/extracted/super

cd cpp/extracted/super
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/super", "file": "super.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-c","super.cpp","-o","super.o"]},
{"directory": "$root/cpp/extracted/super", "file": "superstub.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-c","superstub.cpp","-o","superstub.o"]}]
JSON2
rm -f super.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o super.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/super/super.raw.rs /tmp/cnc_super.1.rs
python3 tools/patch_super_output.py /tmp/cnc_super.1.rs /tmp/cnc_super.2.rs
cp /tmp/cnc_super.2.rs rust/cnc_super/src/generated.rs
cp cpp/extracted/super/super.raw.rs rust/cnc_super/generated/super.raw.rs
rm -f cpp/extracted/super/compile_commands.json cpp/extracted/super/super.raw.rs super.o
echo "done"
