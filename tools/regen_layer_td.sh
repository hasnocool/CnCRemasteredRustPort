#!/usr/bin/env bash
# Re-translate cpp/extracted/layer_td (`LayerClass` Tiberian Dawn twin).
# Closure: layer.cpp, its layer.h, and layerstub.h -- the de-virtualised
# `DynamicVectorClass<ObjectClass *>` storage surface (`Length`, `Count`,
# `Clear`, `Resize`, `Add`, both `operator[]`) and the de-virtualised
# `ObjectClass` sort key with its two comparison operators. `layerstub.cpp` is
# the harness's second TU (the out-of-unit `Load`/`Save`/`Code_Pointers`/
# `Decode_Pointers` vtable members) and is not translated.
#
# `tools/prepare_layer_td.py` runs first and asserts the extraction is still
# prepared: `function.h` routed at the stub, `vector.h` gone, the template base
# narrowed, the extraction compiles to 0 errors under the compile_commands
# flags, every closure name is reached, and the stub carries exactly that
# closure (`COORDINATE` 32 bits, capacity 256, `GrowthStep` 10).
#
# `tools/patch_layer_td_output.py` is the second post-step and asserts the
# shape and every shipped value, rebuilding the flattened layout, publishing
# the fields, adding the implicit constructor and rebinding the base calls the
# flattening made ill-typed.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-/tmp/opencode/cpp2rust/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_layer_td.py" cpp/extracted/layer_td

cd cpp/extracted/layer_td
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/layer_td", "file": "layer.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","layer.cpp","-o","layer.o"]}]
JSON2
rm -f layer.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o layer.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/layer_td/layer.raw.rs /tmp/cnc_layer_td.1.rs
python3 tools/patch_layer_td_output.py /tmp/cnc_layer_td.1.rs /tmp/cnc_layer_td.2.rs
cp /tmp/cnc_layer_td.2.rs rust/cnc_layer_td/src/generated.rs
mkdir -p rust/cnc_layer_td/generated
cp cpp/extracted/layer_td/layer.raw.rs rust/cnc_layer_td/generated/layer.raw.rs
rm -f cpp/extracted/layer_td/compile_commands.json cpp/extracted/layer_td/layer.raw.rs cpp/extracted/layer_td/layer.o
echo "done"
