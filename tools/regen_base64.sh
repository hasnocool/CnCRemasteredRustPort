#!/usr/bin/env bash
# Re-translate cpp/extracted/base64 (the Base64 codec extracted from
# REDALERT/BASE64.CPP) and regenerate the checked-in Rust.
#
# The extraction's one pre-pass (the `SubCode` bitfield union rewritten as
# explicit shifts of `packet.Raw`, because cpp2rust mistranslates bitfields into
# full-width fields) is asserted here, so a re-translation cannot silently lose
# it.
#
# No per-module patch script: the normalisation is entirely generic.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"
cpp2rust="${CPP2RUST:-/tmp/opencode/cpp2rust/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

cd cpp/extracted/base64
python3 - <<'PY'
import json, os

def args(file):
    return [
        "clang", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
        "-DTRUE_FALSE_DEFINED", "-I.", "-c", file, "-o", file + ".o",
    ]

json.dump(
    [{"directory": os.getcwd(), "file": "base64.cpp", "arguments": args("base64.cpp")}],
    open("compile_commands.json", "w"), indent=1,
)
PY
rm -f base64.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o base64.raw.rs
cd "$root"
grep -q 'packet.Raw >> 18' cpp/extracted/base64/base64.cpp || {
    echo "the bitfield pre-pass was lost from base64.cpp" >&2
    exit 1
}
python3 tools/normalize_cpp2rust.py cpp/extracted/base64/base64.raw.rs rust/cnc_base64/src/generated.rs
cp cpp/extracted/base64/base64.raw.rs rust/cnc_base64/generated/base64.raw.rs
rm -f cpp/extracted/base64/compile_commands.json cpp/extracted/base64/base64.raw.rs
echo "done"