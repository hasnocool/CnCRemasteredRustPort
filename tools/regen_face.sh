#!/usr/bin/env bash
# Re-translate cpp/extracted/face (`Desired_Facing8`, `Desired_Facing256`).
# Closure: face.cpp plus face.h -- which is the *whole* of it, because the live
# code reaches only what FACE.H itself declares. There is no stub, because there
# is nothing to stub.
#
# `tools/prepare_face.py` runs first and asserts the extraction is still prepared:
# `function.h` dropped (the umbrella contributes nothing this unit uses), both
# functions and every closure name still reached.
#
# `tools/patch_face_output.py` is the second post-step, and its assertions are the
# unit's shape: both functions, `DirType`'s ten values, and all four operators
# masking to a byte -- because a sum of two facings must still be a facing.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-/tmp/opencode/cpp2rust/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_face.py" cpp/extracted/face

cd cpp/extracted/face
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/face", "file": "face.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","face.cpp","-o","face.o"]}]
JSON2
rm -f face.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o face.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/face/face.raw.rs /tmp/cnc_face.1.rs
python3 tools/patch_face_output.py /tmp/cnc_face.1.rs /tmp/cnc_face.2.rs
cp /tmp/cnc_face.2.rs rust/cnc_face/src/generated.rs
cp cpp/extracted/face/face.raw.rs rust/cnc_face/generated/face.raw.rs
rm -f cpp/extracted/face/compile_commands.json cpp/extracted/face/face.raw.rs
echo "done"