#!/usr/bin/env bash
# Re-translate cpp/extracted/cargo (`CargoClass`).
#
# `REDALERT/CARGO.CPP` is 39 own live lines: `Attach`, `Detach_Object` and
# `Attached_Object`. The closure is the object model the three members touch:
#
#   1. `function.h` is routed at `cargo.h`, which includes `cargostub.h` right
#      after its guard. The stub flattens the shipped
#      `ObjectClass -> TechnoClass -> FootClass` chain into one `FootClass`
#      because the unit reaches only `Next` and `Limbo`; `ObjectClass` and
#      `TechnoClass` are aliases of the flattened class.
#   2. `Quantity` stays the shipped `unsigned char` and `CargoHold` a
#      `FootClass *`; `patch_cargo_output.py` asserts both and the byte width.
#   3. `patch_cargo_output.py` is the post-step. It asserts the shipped shape
#      (both fields, both pointers, all three members, the `Quantity = 0`
#      recount, the `postfix_dec` detach) and publishes the two private fields
#      so the wrapper and the differential harness can read them.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-/tmp/opencode/cpp2rust/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_cargo.py" cpp/extracted/cargo

cd cpp/extracted/cargo
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/cargo", "file": "cargo.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","cargo.cpp","-o","cargo.o"]}]
JSON2
rm -f cargo.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o cargo.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/cargo/cargo.raw.rs /tmp/cnc_cargo.1.rs
python3 tools/patch_cargo_output.py /tmp/cnc_cargo.1.rs /tmp/cnc_cargo.2.rs
cp /tmp/cnc_cargo.2.rs rust/cnc_cargo/src/generated.rs
mkdir -p rust/cnc_cargo/generated
cp cpp/extracted/cargo/cargo.raw.rs rust/cnc_cargo/generated/cargo.raw.rs
rm -f cpp/extracted/cargo/compile_commands.json cpp/extracted/cargo/cargo.raw.rs cpp/extracted/cargo/cargo.o
echo "done"
