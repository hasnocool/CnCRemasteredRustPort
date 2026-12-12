#!/usr/bin/env bash
# Re-translate cpp/extracted/internet (REDALERT/INTERNET.CPP).
#
# Closure: `internetstub.cpp` (Session/Special/Options, the file and
# DDE recorders, the INI readers) and `internet.cpp` (the shipped
# bodies), in that order so the post-step's numeric suffixes are
# stable.
#
# `tools/prepare_internet.py` runs first and asserts the extraction
# is still prepared: the umbrellas routed, every live function
# present, and 0 compile errors in both TUs under the shipped defines.
#
# `tools/patch_internet.py` is the post-step: it reroutes `atol` and
# `strrchr` onto the crate helpers and restores the one-bit
# truncation on the two INI writes into `SpecialClass`.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_internet.py" cpp/extracted/internet
find "$root/cpp/extracted/internet" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"

cd cpp/extracted/internet
python3 - <<'PY'
import json, os
root = os.getcwd()
def args(file):
    return [
        "clang", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
        "-DTRUE_FALSE_DEFINED", "-DENGLISH", "-DWIN32", "-DNDEBUG",
        "-D_WINDOWS", "-D_USRDLL", "-DREDALERT_EXPORTS",
        "-ftrivial-auto-var-init=zero",
        "-I.", "-isystem", os.path.join(root, "..", "..", "win32shim"),
        "-c", file, "-o", file + ".o",
    ]
files = ["internetstub.cpp", "internet.cpp"]
json.dump(
    [{"directory": root, "file": f, "arguments": args(f)} for f in files],
    open("compile_commands.json", "w"), indent=1,
)
PY
rm -f internet.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o internet.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/internet/internet.raw.rs /tmp/cnc_internet.1.rs
python3 tools/patch_internet.py /tmp/cnc_internet.1.rs /tmp/cnc_internet.2.rs
mkdir -p rust/cnc_internet/generated
cp /tmp/cnc_internet.2.rs rust/cnc_internet/src/generated.rs
cp cpp/extracted/internet/internet.raw.rs rust/cnc_internet/generated/internet.raw.rs
rm -f cpp/extracted/internet/compile_commands.json cpp/extracted/internet/internet.raw.rs \
      cpp/extracted/internet/internetstub.o cpp/extracted/internet/internet.o
echo "done"
