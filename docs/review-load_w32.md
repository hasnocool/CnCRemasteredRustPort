# Module Review — load_w32

Date: 2026-12-20 · Read-only
Scope: `cpp/extracted/load_w32/` vs `rust/cnc_load_w32/`

## Verdict: sound

## Findings

| Sev | Finding | Evidence |
|---|---|---|
| info | `HORIZONTAL` case is a no-op in both sides (cpp `#if LIB_EXTERNS_RESOLVED` guard, rust `break 'switch`) — uncompressed output not produced for HORIZONTAL | `cpp/extracted/load_w32/load.cpp` Uncompress_Data; `generated.rs:~545` |
| info | `CompHeaderType` Size/Skip not byte-swapped (AMIGA path removed) — fine for WIN32 target | `generated.rs:33` |
| low | `BufferClass::construct_2` allocates via `Vec::from_elem(0, size)` + `mem::forget` (leaks by design, matches C++ raw malloc semantics) | `generated.rs:47-58` |
| low | `Load_Uncompress` reads 2-byte size into `isize` as u32 (little-endian), matches cpp `Read_File(fd, (char*)&isize, 2L)` | `generated.rs:480-486` |
| info | `unsafe` throughout generated.rs (expected for transliteration) | `generated.rs` |

## Verified good

- `Load_Data`/`Write_Data`: fd open/read/close sequence identical to cpp.
- `Load_Alloc_Data`: File_Size → Alloc → conditional Read_File → Close_File.
- `Load_Uncompress`: header read, skip-size handling (reserved_data read vs Seek_File), header-zeroing, pointer adjust `Get_Size - (isize+8)`, Mem_Copy of 8 bytes, Read_File of remaining, Uncompress_Data — all match cpp.
- `Uncompress_Data`: null check, Size/Skip/Method extraction, `Add_Long_To_Pointer(src, sizeof(CompHeaderType)+skip)`, NOCOMPRESS→Mem_Copy, LCW→LCW_Uncompress, HORIZONTAL→no-op, default→Mem_Copy.
- `lib.rs` extern wrappers null-check `name`/`ptr`/`file`/`uncomp`/`dest`; `uncompress_data` passes through.
- Tests present: `tests/parity.rs` (252 lines) — load/write/missing-file/uncompress paths.

## Not run

- `cargo test -p cnc_load_w32` — not executed.
- Harness differential — not executed.
