#!/usr/bin/env bash
# Re-translate cpp/extracted/version (Red Alert's version unit).
#
# VERSION.CPP is wrapped whole in `#if (0)` (VERSION.CPP:44-850), so the
# measured live unit is 0 own live lines with an empty class set: no
# function, no global, no type. The translation is only the init marker.
#
# tools/prepare_version.py runs first and asserts the extraction is still
# prepared: the header routed at versionstub.h, the single `#if (0)` guard
# in version.cpp, the empty closure, and 0 compile errors.
#
# tools/patch_version_output.py is the post-step, asserting that the
# translation is exactly the init marker and nothing beyond it.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-/var/tmp/cpp2rust-src/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_version.py" cpp/extracted/version

cd cpp/extracted/version
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/version", "file": "version.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-c","version.cpp","-o","version.o"]}]
JSON2
rm -f version.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o version.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/version/version.raw.rs /tmp/cnc_version.1.rs
python3 tools/patch_version_output.py /tmp/cnc_version.1.rs /tmp/cnc_version.2.rs
cp /tmp/cnc_version.2.rs rust/cnc_version/src/generated.rs
mkdir -p rust/cnc_version/generated
cp cpp/extracted/version/version.raw.rs rust/cnc_version/generated/version.raw.rs
rm -f cpp/extracted/version/compile_commands.json cpp/extracted/version/version.raw.rs cpp/extracted/version/version.o
echo "done"
