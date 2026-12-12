#!/usr/bin/env python3
"""Normalise the ``jshell`` extraction for cpp2rust and pin its closure.

``REDALERT/JSHELL.CPP`` includes ``function.h`` (the umbrella that pulls in the
whole object model) and ``wwfile.h`` (the pure-virtual file interface).
Measured with ``tools/measure_units.py --defines shipped``: 173 own live lines
and the ``*Class`` set ``['BufferClass', 'CCFileClass', 'FileClass',
'PaletteClass', 'RGBClass']``. None is derived from by the unit; they are
de-virtualised in ``jshellstub.h`` with the shipped bodies.

This pass:

* routes ``#include "function.h"``/``"wwfile.h"`` at the unit's own
  ``jshell.h`` (which includes ``jshellstub.h``);
* pins the Win32 ``long``/``unsigned long`` to ``int32_t``/``uint32_t`` in the
  extraction, skipping comment lines (the shipped unit is 32-bit);
* compiles ``jshell.cpp`` and ``jshellstub.cpp`` with the exact flags the regen
  ``compile_commands.json`` uses and asserts 0 errors;
* asserts all eleven functions survive, every closure word is carried, and a
  probe over the shipped arithmetic, the layouts and the file/table seams.

Idempotent: every rewrite guards its post state. Usage: prepare_jshell.py [DIR]
"""
import json
import re
import subprocess
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from class_hierarchy import scan_hierarchy

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "jshell"

# The shipped functions.
MEMBERS = (
    "Small_Icon",
    "Set_Window",
    "Fatal",
    "Load_Uncompress",
    "Load_Picture",
    "Load_Alloc_Data",
    "Translucent_Table_Size",
    "Build_Translucent_Table",
    "Conquer_Build_Translucent_Table",
    "Make_Fading_Table",
    "Conquer_Build_Fading_Table",
)

# The closure names the source reaches (the stub must carry all of them plus
# the constants only the seam implementation uses).
CLOSURE_SOURCE = (
    "IControl_Type",
    "WindowList",
    "WINDOWX",
    "WINDOWY",
    "WINDOWWIDTH",
    "WINDOWHEIGHT",
    "CompHeaderType",
    "TLucentType",
    "BuffType",
    "BufferClass",
    "FileClass",
    "CCFileClass",
    "PaletteClass",
    "RGBClass",
    "PicturePlaneType",
    "Mem_Copy",
    "Uncompress_Data",
    "Build_Fading_Table",
    "Conquer_Build_Fading_Table",
    "Prog_End",
    "Mono_Printf",
    "RunningAsDLL",
    "SEEK_CUR",
)

CLOSURE_STUB = CLOSURE_SOURCE + (
    "WINDOWFCOL",
    "WINDOWBCOL",
    "WINDOWCURSORX",
    "WINDOWCURSORY",
    "NOCOMPRESS",
    "LCW",
    "SEEK_SET",
    "SEEK_END",
    "Emergency_Exit",
    "CCFile_Test_Data",
    "CCFile_Test_Size",
)

# ``long``-bearing spellings the source must not carry after the pin. Comment
# lines are skipped, so the prose "9 bytes long" is not a violation.
LONG_WORDS = (
    r"(?<![A-Za-z0-9_])unsigned\s+long(?![A-Za-z0-9_])",
    r"(?<![A-Za-z0-9_])long(?![A-Za-z0-9_])",
)

PROBE = r"""
#include "jshell.h"
#include <cstdio>

int main()
{
	/* The 32-bit layouts. */
	std::printf("sz %d %d %d %d %d %d\n", (int)sizeof(IControl_Type),
		(int)sizeof(CompHeaderType), (int)sizeof(TLucentType),
		(int)sizeof(BufferClass), (int)sizeof(RGBClass),
		(int)sizeof(PaletteClass));
	std::printf("off %d %d %d %d\n", (int)offsetof(IControl_Type, Size),
		(int)offsetof(IControl_Type, Icons), (int)offsetof(IControl_Type, ColorMap),
		(int)offsetof(IControl_Type, Map));
	std::printf("file %d %d\n", (int)sizeof(FileClass),
		(int)sizeof(((FileClass*)0)->DataSize));

	/* Small_Icon: a set with map[0]=0, icon 0 = bytes 0x10.., 3x3 centres. */
	unsigned char set[4096];
	for (int i = 0; i < (int)sizeof(set); i++) set[i] = (unsigned char)i;
	IControl_Type * icon = (IControl_Type *)set;
	icon->Map = 256;
	icon->Icons = 512;
	set[256] = 0;
	unsigned char * data = set + 512;
	for (int i = 0; i < 24 * 24; i++) data[i] = (unsigned char)(i * 7 + 1);
	unsigned char * small = (unsigned char *)Small_Icon(set, 0);
	std::printf("icon");
	for (int i = 0; i < 9; i++) std::printf(" %d", small[i]);
	std::printf("\n");

	/* Set_Window stores the four values unchanged (RA has no >>3). */
	for (int i = 0; i < 16; i++) for (int j = 0; j < 8; j++) WindowList[i][j] = 0;
	Set_Window(2, 9, 4, 19, 7);
	std::printf("win %d %d %d %d\n", WindowList[2][WINDOWX],
		WindowList[2][WINDOWY], WindowList[2][WINDOWWIDTH],
		WindowList[2][WINDOWHEIGHT]);

	std::printf("tsize %d %d %d\n", (int)Translucent_Table_Size(0),
		(int)Translucent_Table_Size(3), (int)Translucent_Table_Size(7));

	/* A NOCOMPRESS file through Load_Uncompress: the unit reads a two-byte
	** declared size first, then the CompHeaderType. */
	unsigned char file[32];
	for (int i = 0; i < 32; i++) file[i] = 0;
	CompHeaderType * hdr = (CompHeaderType *)(file + 2);
	hdr->Method = NOCOMPRESS;
	hdr->pad = 0;
	hdr->Size = 5;
	hdr->Skip = 0;
	unsigned short declared = (unsigned short)(sizeof(CompHeaderType) + 5);
	file[0] = (unsigned char)(declared & 0xFF);
	file[1] = (unsigned char)(declared >> 8);
	for (int i = 0; i < 5; i++) file[2 + sizeof(CompHeaderType) + i] = (unsigned char)(0xA0 + i);
	unsigned char scratch[16];
	unsigned char dest[16];
	for (int i = 0; i < 16; i++) { scratch[i] = 0; dest[i] = 0; }
	BufferClass sb(scratch, 16);
	BufferClass db(dest, 16);
	CCFile_Test_Data = file;
	CCFile_Test_Size = sizeof(CompHeaderType) + 7;
	FileClass fc;
	fc.Data = file;
	fc.DataSize = sizeof(CompHeaderType) + 7;
	std::printf("uncomp %d %d %d %d %d %d %d\n", (int)Load_Uncompress(fc, sb, db, 0),
		dest[0], dest[1], dest[2], dest[3], dest[4], fc.Is_Open());
	std::printf("lp %d\n", Load_Picture("anything", sb, db, 0, BM_MCGA));

	/* The translucent table: 256 remap bytes then one fade table per control. */
	PaletteClass pal;
	for (int i = 0; i < 256; i++) pal[i] = RGBClass((unsigned char)i,
		(unsigned char)(255 - i), (unsigned char)(i * 3));
	TLucentType controls[2] = {{7, 200, 128, 0}, {9, 240, 64, 0}};
	unsigned char table[256 + 256 * 2];
	for (int i = 0; i < (int)sizeof(table); i++) table[i] = 0;
	void * built = Build_Translucent_Table(pal, controls, 2, table);
	std::printf("bt %d %d %d %d %d %d %d\n", built == (void *)table,
		table[0], table[7], table[9], table[8], table[256], table[257]);
	std::printf("bth %d %d %d %d\n", table[300], table[400], table[500], table[511]);

	void * conquered = Conquer_Build_Translucent_Table(pal, controls, 2, table);
	std::printf("ct %d %d %d %d %d %d\n", conquered == (void *)table,
		table[0], table[1], table[7], table[239], table[240]);
	std::printf("cth %d %d %d %d\n", table[300], table[400], table[500], table[511]);

	unsigned char fade[256];
	for (int i = 0; i < 256; i++) fade[i] = 0;
	void * made = Make_Fading_Table(pal, fade, 200, 128);
	std::printf("mf %d %d %d %d %d\n", made == (void *)fade,
		fade[0], fade[1], fade[128], fade[255]);
	for (int i = 0; i < 256; i++) fade[i] = 0;
	void * cfade = Conquer_Build_Fading_Table(pal, fade, 240, 64);
	std::printf("cf %d %d %d %d %d\n", cfade == (void *)fade,
		fade[0], fade[1], fade[239], fade[255]);
	return 0;
}
"""

EXPECTED = (
    # `WIN32LIB/TILE.H:71-87` (40 bytes), `IFF.H` (12), `FUNCTION.H` (4),
    # `BUFFER.H` (16), `RGB.H` (3), `PALETC.H` (768).
    "sz 40 12 4 16 3 768",
    "off 12 16 32 36",
    # `WWFILE.H` de-virtualised: 5 fields, the mounted-bytes seam.
    "file 24 4",
    # `Small_Icon`: the nine shipped centre offsets through the mounted set.
    "icon 189 245 45 253 53 109 61 117 173",
    # `Set_Window` stores the four values unchanged in Red Alert.
    "win 9 4 19 7",
    # `Translucent_Table_Size`: 256 + 256*count.
    "tsize 256 1024 2048",
    # `Load_Uncompress` over a NOCOMPRESS file: the 5 bytes and a closed file.
    "uncomp 5 160 161 162 163 164 0",
    # `Load_Picture` divides by 8000: 5 / 8000 is 0.
    "lp 0",
    # `Build_Translucent_Table`: 0xFF fill, source colours, then fades.
    "bt 1 255 0 1 255 100 100",
    "bth 123 207 223 228",
    # `Conquer_Build_Translucent_Table`: same remap bytes, shadow fades.
    "ct 1 255 255 0 255 255",
    "cth 240 240 244 255",
    # `Make_Fading_Table` and `Conquer_Build_Fading_Table`.
    "mf 1 100 100 199 228",
    "cf 1 0 240 240 255",
)


def strip_comment_lines(text: str) -> str:
    kept = []
    for line in text.splitlines():
        stripped = line.lstrip()
        if stripped.startswith(("*", "//", "/*")):
            kept.append("")
        else:
            kept.append(line)
    return "\n".join(kept)


def compile_errors(root: Path, source: str) -> int:
    out = subprocess.run(
        ["clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
         "-DTRUE_FALSE_DEFINED", "-I", str(root),
         "-c", str(root / source), "-o", str(root / (source + ".o"))],
        capture_output=True, text=True, errors="replace", timeout=180)
    if out.returncode != 0:
        sys.stderr.write(out.stderr)
    return out.stderr.count("error:")


def pin_widths(path: Path) -> bool:
    text = path.read_text()
    changed = False
    out = []
    for line in text.splitlines(True):
        stripped = line.lstrip()
        if stripped.startswith(("*", "//", "/*")):
            out.append(line)
            continue
        new = re.sub(LONG_WORDS[0], "uint32_t", line)
        new = re.sub(LONG_WORDS[1], "int32_t", new)
        if new != line:
            changed = True
        out.append(new)
    if changed:
        path.write_text("".join(out))
    return changed


def run_probe(root: Path) -> list:
    probe = root / "_prepare_probe.cpp"
    binary = root / "_prepare_probe"
    probe.write_text(PROBE)
    try:
        build = subprocess.run(
            ["clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
             "-DTRUE_FALSE_DEFINED", "-I", str(root), str(probe),
             str(root / "jshell.cpp"), str(root / "jshellstub.cpp"),
             "cpp/extracted/lcwuncmp/lcwuncmp.cpp", "-o", str(binary)],
            capture_output=True, text=True, timeout=180, cwd=root.parents[2])
        if build.returncode != 0:
            sys.stderr.write(build.stderr)
            raise SystemExit("prepare_jshell: the probe does not compile")
        out = subprocess.run([str(binary)], capture_output=True, text=True,
                             timeout=120)
        if out.returncode != 0:
            raise SystemExit("prepare_jshell: the probe does not run")
        return out.stdout.splitlines()
    finally:
        probe.unlink(missing_ok=True)
        binary.unlink(missing_ok=True)


HOIST_ONLY_PAIRS = [
    ("CCFileClass", "FileClass"),
]

def write_hierarchy(root: Path) -> None:
    """Write hierarchy.json from the module headers for normalize."""
    texts = {
        h.name: h.read_text(errors="replace")
        for h in sorted(root.glob("*.h"))
    }
    manifest = scan_hierarchy(texts, hoist_only_pairs=HOIST_ONLY_PAIRS)
    keep = set(HOIST_ONLY_PAIRS)
    manifest["pairs"] = [
        p for p in manifest["pairs"]
        if (p["derived"], p["base"]) in keep]
    (root / "hierarchy.json").write_text(
        json.dumps(manifest, indent=2) + "\n")

def main() -> int:
    root = (Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT).resolve()
    for name in ("jshell.cpp", "jshell.h", "jshellstub.h", "jshellstub.cpp"):
        if not (root / name).exists():
            raise SystemExit("prepare_jshell: missing %s" % name)

    source = (root / "jshell.cpp").read_text()

    # --- the umbrella is gone; the module header reaches the closure ------
    routed = '#include\t"jshell.h"'
    if routed not in source:
        source = source.replace(
            '#include\t"function.h"\n#include\t"wwfile.h"', routed)
        (root / "jshell.cpp").write_text(source)
    source = (root / "jshell.cpp").read_text()
    if "function.h" in source or "wwfile.h" in source:
        raise SystemExit("prepare_jshell: an umbrella include survived")
    if '#include "jshellstub.h"' not in (root / "jshell.h").read_text():
        raise SystemExit("prepare_jshell: jshell.h does not reach the stub")

    # --- the Win32 widths are pinned --------------------------------------
    pin_widths(root / "jshell.cpp")
    code = strip_comment_lines((root / "jshell.cpp").read_text())
    for pattern in LONG_WORDS:
        if re.search(pattern, code):
            raise SystemExit(
                "prepare_jshell: a bare Win32 `long` survived the pin: %r"
                % re.search(pattern, code).group(0))
    for spelling in ("int32_t Load_Uncompress(", "int32_t Translucent_Table_Size(",
                     "int32_t size = file.Size();", "return((int32_t)size);"):
        if spelling not in (root / "jshell.cpp").read_text():
            raise SystemExit(
                "prepare_jshell: the pinned width %r is missing" % spelling)

    # --- compile ----------------------------------------------------------
    errors = compile_errors(root, "jshell.cpp") + compile_errors(root, "jshellstub.cpp")
    for leftover in ("jshell.cpp.o", "jshellstub.cpp.o"):
        (root / leftover).unlink(missing_ok=True)
    if errors != 0:
        raise SystemExit("prepare_jshell: %d compile errors in the extraction"
                         % errors)

    # --- every function and closure word survives -------------------------
    code = strip_comment_lines((root / "jshell.cpp").read_text())
    stub = (strip_comment_lines((root / "jshellstub.h").read_text()) + "\n" +
            strip_comment_lines((root / "jshell.h").read_text()))
    for name in MEMBERS:
        if not re.search(r"\b%s\b" % re.escape(name), code):
            raise SystemExit("prepare_jshell: function %s is missing" % name)
    for name in CLOSURE_SOURCE:
        if not re.search(r"\b%s\b" % re.escape(name), code):
            raise SystemExit("prepare_jshell: the source no longer reaches %s" % name)
    for name in CLOSURE_STUB:
        if not re.search(r"\b%s\b" % re.escape(name), stub):
            raise SystemExit("prepare_jshell: the stub does not carry %s" % name)

    write_hierarchy(root)
    print("prepare_jshell: function.h routed at jshell.h; 0 errors, "
          "%d functions, %d closure names verified"
          % (len(MEMBERS), len(CLOSURE_STUB)))
    if EXPECTED is not None:
        actual = run_probe(root)
        if actual != list(EXPECTED):
            for got, want in zip(actual, EXPECTED):
                if got != want:
                    raise SystemExit(
                        "prepare_jshell: pinned value mismatch\n  got  %r\n  want %r"
                        % (got, want))
            raise SystemExit("prepare_jshell: the probe printed %d lines, expected %d"
                             % (len(actual), len(EXPECTED)))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
