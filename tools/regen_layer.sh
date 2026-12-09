#!/usr/bin/env bash
# Re-translate cpp/extracted/layer (`LayerClass` from REDALERT/LAYER.CPP).
# Closure: layer.cpp, its layer.h, and layerstub.h -- the flattened
# `DynamicVectorClass<ObjectClass *>` plus the reached `ObjectClass` members.
# `layerstub.cpp` is the harness's vtable TU and is not translated.
#
# `tools/prepare_layer.py` runs first and asserts the extraction is still
# prepared: `function.h` routed away, `vector.h` gone, the base flattened to
# the concrete instantiation, the extraction compiles to 0 errors under the
# compile_commands flags, every closure name is reached, and the stub carries
# exactly that closure (`COORDINATE` four bytes, growth step 10, default size
# 0, `Sort_Y`'s `return Coord`, both comparison operators).
#
# `tools/patch_layer_output.py` is the second post-step and asserts the shipped
# shape and arithmetic before rewriting: it re-emits `ObjectClass::Sort_Y`,
# flattens the base pointer conversion into `LayerClass` wrappers, frees the
# vector with the count it was allocated with, and restores the placement-new
# array branch.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-/tmp/opencode/cpp2rust/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_layer.py" cpp/extracted/layer

cd cpp/extracted/layer
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/layer", "file": "layer.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","layer.cpp","-o","layer.o"]}]
JSON2
rm -f layer.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o layer.raw.rs
cd "$root"
mkdir -p rust/cnc_layer/generated
python3 tools/normalize_cpp2rust.py cpp/extracted/layer/layer.raw.rs /tmp/cnc_layer.1.rs
python3 tools/patch_layer_output.py /tmp/cnc_layer.1.rs /tmp/cnc_layer.2.rs
cp /tmp/cnc_layer.2.rs rust/cnc_layer/src/generated.rs
cp cpp/extracted/layer/layer.raw.rs rust/cnc_layer/generated/layer.raw.rs
rm -f cpp/extracted/layer/compile_commands.json cpp/extracted/layer/layer.raw.rs cpp/extracted/layer/layer.o
echo "done"
