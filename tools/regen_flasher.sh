#!/usr/bin/env bash
# Re-translate cpp/extracted/flasher (`FlasherClass`). Closure: flasher.cpp plus
# flasher.h, which reaches the two names the umbrella `function.h` used to supply
# through flasherstub.h.
#
# `tools/prepare_flasher.py` runs first and asserts the extraction is still
# prepared: `function.h` routed at the stub, the module's own logic untouched,
# and `MonoClass`/`Debug_Dump` absent from the *preprocessed* output -- which is
# the same check that proved the module migratable, because `#ifdef CHEAT_KEYS`
# is not defined anywhere in the tree.
#
# `tools/patch_flasher_output.py` is the second post-step, and it asserts
# `HOUSE_COUNT` is spelled 20 in both the array bound and the loops.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_flasher.py" cpp/extracted/flasher

cd cpp/extracted/flasher
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/flasher", "file": "flasher.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","flasher.cpp","-o","flasher.o"]}]
JSON2
rm -f flasher.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o flasher.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/flasher/flasher.raw.rs /tmp/cnc_flasher.1.rs --bitfields cpp/extracted/flasher/bitfields.json
python3 tools/patch_flasher_output.py /tmp/cnc_flasher.1.rs /tmp/cnc_flasher.2.rs
cp /tmp/cnc_flasher.2.rs rust/cnc_flasher/src/generated.rs
cp cpp/extracted/flasher/flasher.raw.rs rust/cnc_flasher/generated/flasher.raw.rs
rm -f cpp/extracted/flasher/compile_commands.json cpp/extracted/flasher/flasher.raw.rs
echo "done"