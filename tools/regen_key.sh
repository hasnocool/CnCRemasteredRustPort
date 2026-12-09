#!/usr/bin/env bash
# Re-translate cpp/extracted/key (WWKeyboardClass, REDALERT/KEY.CPP).
#
# The unit is one class and a circular buffer, and the wall it was recorded
# against is the Win32 user32 surface it calls: `GetKeyState`, `ToAscii`,
# `PeekMessage` and the rest. Those are *declared* by the shim
# (`cpp/win32shim/windows.h`) and *implemented* by the harness under the same
# names, so both sides of the differential read one keyboard state.
#
# `tools/prepare_key.py` runs first and asserts the extraction is still
# prepared: `monoc.h` dropped at its include (no live line names `MonoClass`),
# `To_ASCII`'s buffer declared at the API's `WORD` width, the shipped
# `#if (0)` message path still compiled out, and all 21 members present.
#
# `tools/patch_key_output.py` is the post-step. Its assertions are the unit's
# shape: the buffer is 256 `u16` and `KeyState` 256 bytes, the ring arithmetic
# is the shipped `% ARRAY_SIZE(Buffer)`, and `Available_Buffer_Room` keeps its
# three-way spelling.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"

cpp2rust="${CPP2RUST:-/tmp/opencode/cpp2rust/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_key.py" cpp/extracted/key

cd cpp/extracted/key
cat > compile_commands.json <<JSON
[{"directory": "$root/cpp/extracted/key", "file": "key.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-DWIN32","-I.","-isystem","$root/cpp/win32shim","-c","key.cpp","-o","key.o"]}]
JSON
rm -f key.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o key.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/key/key.raw.rs /tmp/cnc_key.1.rs
python3 tools/patch_key_output.py /tmp/cnc_key.1.rs /tmp/cnc_key.2.rs
cp /tmp/cnc_key.2.rs rust/cnc_key/src/generated.rs
cp cpp/extracted/key/key.raw.rs rust/cnc_key/generated/key.raw.rs
rm -f cpp/extracted/key/compile_commands.json cpp/extracted/key/key.raw.rs key.o
echo "done"
