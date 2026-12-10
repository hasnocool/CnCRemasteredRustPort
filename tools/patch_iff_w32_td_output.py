#!/usr/bin/env python3
"""Post-cpp2rust fixes for TIBERIANDAWN/WIN32LIB/IFF.CPP (cnc_iff_w32_td).

`libc::fopen/fclose/fseek/ftell` and `::libc::FILE/c_long/SEEK_*` mapped
onto the cnc_support libcshim cnc_f* wrappers (FILE* becomes c_void*
throughout); fread_unsafe/fwrite_unsafe -> cnc_fread/cnc_fwrite; stable
names for the suffixed unit and stub functions.
"""
import re, sys
from pathlib import Path
NAMES = ("Open_Iff_File", "Close_Iff_File", "Get_Iff_Chunk_Size", "Read_Iff_Chunk", "Write_Iff_Chunk",
         "Open_File", "Close_File", "Read_File", "Write_File", "Seek_File", "Reverse_Long")
def main():
    src, dst = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()
    for name in NAMES:
        assert re.search(r"\b%s_\d+\b" % name, text), f"{name} missing"
    assert "CNC_IFF_W32_TD_Reset" in text, "recorder missing"
    text = text.replace("::libc::FILE", "c_void")
    text = text.replace("libc::fopen(", "cnc_fopen(")
    text = text.replace("libc::fclose(", "cnc_fclose(")
    text = text.replace("libc::fseek(", "cnc_fseek(")
    text = text.replace("libc::ftell(", "cnc_ftell(")
    text = text.replace("::libc::c_long", "i64")
    text = text.replace("::libc::SEEK_END", "2")
    text = text.replace("::libc::SEEK_SET", "0")
    text = text.replace("::libc::SEEK_CUR", "1")
    text = text.replace("fread_unsafe(", "cnc_fread(")
    text = text.replace("fwrite_unsafe(", "cnc_fwrite(")
    assert "libc::" not in text, "unmapped libc reference remains"
    for name in NAMES:
        text = re.sub(r"\b%s_\d+\b" % name, name, text)
    text = re.sub(r"\b(CNC_IFF_W32_TD_[A-Za-z]+?)_\d+\b", r"\1", text)
    dst.write_text(text)
    return 0
if __name__ == "__main__":
    raise SystemExit(main())
