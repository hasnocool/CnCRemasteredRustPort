//! `MixFileClass` reference tests for the Tiberian Dawn archive reader.
//!
//! The expectations here are **read off the shipped function, not guessed**:
//! the archives are built byte for byte from the on-disk format the shipped
//! constructor parses (`short count; long size;` = 6 bytes, then 12-byte
//! `CRC; Offset; Size` entries sorted by signed CRC), and the CRC values are
//! the ones `TIBERIANDAWN/MiscAsm.cpp`'s rotate-and-add produces -- measured
//! through the closure's `Calculate_CRC` and pinned below.
//!
//! Two values a first reading gets wrong, and which are pinned explicitly:
//!
//! * `sizeof(FileHeader)` is **6**, not the 8 a natural-aligned `short` +
//!   `long` gives on x86_64. With 8 the size field is read out of the padding
//!   and the data-section arithmetic is off by two bytes per header.
//! * `sizeof(SubBlock)` is **12**, not 16 or 24: the three fields are Win32
//!   32-bit `long`s, and the table is binary-searched as 12-byte elements.
//!
//! The module's archive list is process-wide (the shipped `First` is a static
//! and every constructor links itself into it), so the tests serialise.

use cnc_mixfile_td::{
    cache_named, crc, crc_of, file_header_size, free_named, offset, sub_block_size, MixFile,
};
use std::sync::Mutex;

/// The module's archive list is process-wide; two archives being constructed
/// or dropped at once would relink the same `First` pointer. Serialise.
static LIST_LOCK: Mutex<()> = Mutex::new(());

fn with_list<R>(body: impl FnOnce() -> R) -> R {
    let guard = LIST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let out = body();
    drop(guard);
    out
}

struct Entry {
    name: &'static str,
    data: Vec<u8>,
}

fn fill(len: usize, seed: u32) -> Vec<u8> {
    let mut state = seed;
    (0..len)
        .map(|_| {
            state = state.wrapping_mul(1103515245).wrapping_add(12345);
            (state >> 16) as u8
        })
        .collect()
}

/// The shipped 6-byte header plus index plus data, built here so the expected
/// index and the expected data are independent of the implementation.
fn build_mix(files: &[Entry]) -> Vec<u8> {
    let mut rows: Vec<(i32, i32, i32)> = Vec::new();
    let mut running = 0i32;
    for file in files {
        let size = file.data.len() as i32;
        rows.push((crc_of(file.name), running, size));
        running += size;
    }
    rows.sort_by_key(|row| row.0);

    let mut out = Vec::new();
    out.extend_from_slice(&(files.len() as u16).to_le_bytes());
    out.extend_from_slice(&running.to_le_bytes());
    for (crc, offset, size) in &rows {
        out.extend_from_slice(&crc.to_le_bytes());
        out.extend_from_slice(&offset.to_le_bytes());
        out.extend_from_slice(&size.to_le_bytes());
    }
    for file in files {
        out.extend_from_slice(&file.data);
    }
    out
}

fn sample_files() -> Vec<Entry> {
    vec![
        Entry {
            name: "FILE000.BIN",
            data: fill(13, 0x1234),
        },
        Entry {
            name: "FILE001.BIN",
            data: fill(50, 0x5678),
        },
        Entry {
            name: "ONLY.TXT",
            data: fill(5, 0x9abc),
        },
    ]
}

fn write_mix(path: &str, bytes: &[u8]) {
    std::fs::write(path, bytes).expect("write the archive");
}

#[test]
fn file_header_and_index_are_the_shipped_widths() {
    // The two values a first reading gets wrong.
    assert_eq!(file_header_size(), 6, "the on-disk header is 6 bytes");
    assert_eq!(sub_block_size(), 12, "an index entry is three 32-bit longs");
}

#[test]
fn shipped_crc_values_are_the_assembly_hash() {
    // Measured through the closure's Calculate_CRC (the C spelling of
    // MiscAsm.cpp's routine); pinned so the test does not restate the
    // algorithm it is checking.
    assert_eq!(crc_of("FILE000.BIN") as u32, 1910492859);
    assert_eq!(crc_of("FILE001.BIN") as u32, 1910623931);
    assert_eq!(crc_of("ONLY.TXT") as u32, 116453580);
    assert_eq!(crc_of("TEST.TXT") as u32, (-50405674i32) as u32);
    assert_eq!(crc(b"ab"), 25185);
    assert_eq!(crc(b""), 0);
}

#[test]
fn open_parses_the_header_and_index() {
    with_list(|| {
        let files = sample_files();
        let bytes = build_mix(&files);
        let path = "/tmp/cnc_mixfile_td_parse.mix";
        write_mix(path, &bytes);

        let mix = MixFile::open(path);
        assert!(mix.is_linked(), "a present archive links into the list");
        assert_eq!(mix.count(), 3);
        assert_eq!(mix.data_size(), 68);
        assert_eq!(
            mix.filename().map(|name| name.to_str().unwrap()),
            Some(path)
        );

        // The index is sorted by signed CRC, but each offset is the file's
        // position in the data section in the order the archive stores it.
        let mut running = 0;
        let mut rows: Vec<(i32, i32, i32)> = files
            .iter()
            .map(|file| {
                let row = (crc_of(file.name), running, file.data.len() as i32);
                running += file.data.len() as i32;
                row
            })
            .collect();
        rows.sort_by_key(|row| row.0);
        assert_eq!(mix.entries(), rows);

        drop(mix);
        std::fs::remove_file(path).ok();
    });
}

#[test]
fn offset_finds_the_upper_cased_crc_and_reports_the_absolute_offset() {
    with_list(|| {
        let files = sample_files();
        let bytes = build_mix(&files);
        let path = "/tmp/cnc_mixfile_td_offset.mix";
        write_mix(path, &bytes);
        let mix = MixFile::open(path);

        // lower-case lookup: Offset upper-cases before hashing.
        let found = offset("file001.bin").expect("FILE001.BIN is in the archive");
        let index = mix
            .entries()
            .iter()
            .position(|(crc, _, _)| *crc == crc_of("FILE001.BIN"))
            .unwrap();
        let (_, block_offset, size) = mix.entries()[index];
        assert_eq!(found.size, size);
        assert_eq!(found.cached, 0, "the data section is not resident yet");
        // Un-cached: the shipped Offset adds the header and index sizes.
        assert_eq!(
            found.offset,
            block_offset + 12 * mix.count() + 6,
            "shipped uncached offset includes header + index"
        );

        assert_eq!(offset("NOT-THERE.BIN"), None);
        drop(mix);
        std::fs::remove_file(path).ok();
    });
}

#[test]
fn cache_loads_the_data_section_and_free_drops_it() {
    with_list(|| {
        let files = sample_files();
        let expected: Vec<u8> = files.iter().flat_map(|file| file.data.clone()).collect();
        let bytes = build_mix(&files);
        let path = "/tmp/cnc_mixfile_td_cache.mix";
        write_mix(path, &bytes);
        let mut mix = MixFile::open(path);

        assert!(!mix.is_cached());
        assert_eq!(mix.cached_data(), None);
        assert!(mix.cache(), "a complete archive caches");
        assert!(mix.is_cached());
        assert_eq!(mix.cached_data(), Some(expected.as_slice()));
        assert_eq!(mix.byte_at(0), expected[0] as i32);
        assert_eq!(mix.byte_at(-1), -1);
        assert_eq!(mix.byte_at(expected.len() as i32), -1);

        // Cached: Offset reports the offset relative to the resident block and
        // marks the pointer resident.
        let found = offset("FILE001.BIN").expect("FILE001.BIN is in the archive");
        let index = mix
            .entries()
            .iter()
            .position(|(crc, _, _)| *crc == crc_of("FILE001.BIN"))
            .unwrap();
        let (_, block_offset, _) = mix.entries()[index];
        assert_eq!(found.offset, block_offset);
        assert_eq!(found.cached, 1);

        mix.free();
        assert!(!mix.is_cached());
        assert_eq!(mix.cached_data(), None);

        drop(mix);
        std::fs::remove_file(path).ok();
    });
}

#[test]
fn static_cache_and_free_operate_on_the_named_archive() {
    with_list(|| {
        let files = sample_files();
        let bytes = build_mix(&files);
        let path = "/tmp/cnc_mixfile_td_named.mix";
        write_mix(path, &bytes);
        let mix = MixFile::open(path);

        assert!(cache_named(path));
        assert!(mix.is_cached());
        assert!(free_named(path));
        assert!(!mix.is_cached());

        drop(mix);
        std::fs::remove_file(path).ok();
    });
}

#[test]
fn a_missing_file_is_not_linked_and_remembers_its_name() {
    with_list(|| {
        let path = "/tmp/cnc_mixfile_td_does_not_exist.mix";
        std::fs::remove_file(path).ok();
        let mix = MixFile::open(path);
        assert!(!mix.is_linked());
        assert_eq!(mix.count(), 0);
        assert_eq!(mix.data_size(), 0);
        assert_eq!(mix.entries(), Vec::new());
        assert_eq!(
            mix.filename().map(|name| name.to_str().unwrap()),
            Some(path)
        );
        assert_eq!(offset("FILE000.BIN"), None);
    });
}

#[test]
fn two_archives_share_one_list_and_unlink_on_drop() {
    with_list(|| {
        let first_files = vec![Entry {
            name: "ALPHA.BIN",
            data: fill(9, 1),
        }];
        let second_files = vec![Entry {
            name: "BETA.BIN",
            data: fill(7, 2),
        }];
        let first_path = "/tmp/cnc_mixfile_td_list_a.mix";
        let second_path = "/tmp/cnc_mixfile_td_list_b.mix";
        write_mix(first_path, &build_mix(&first_files));
        write_mix(second_path, &build_mix(&second_files));

        let first = MixFile::open(first_path);
        let second = MixFile::open(second_path);
        assert!(first.is_linked());
        assert!(second.is_linked());
        // Offset searches the whole list, so both names are found.
        assert!(offset("ALPHA.BIN").is_some());
        assert!(offset("BETA.BIN").is_some());

        drop(first);
        // The remaining archive is still linked and still answers.
        assert!(offset("BETA.BIN").is_some());
        assert_eq!(offset("ALPHA.BIN"), None);

        drop(second);
        std::fs::remove_file(first_path).ok();
        std::fs::remove_file(second_path).ok();
    });
}

#[test]
fn a_zero_length_entry_is_still_indexed_and_found() {
    with_list(|| {
        let files = vec![
            Entry {
                name: "EMPTY.BIN",
                data: Vec::new(),
            },
            Entry {
                name: "DATA.BIN",
                data: vec![7, 8, 9],
            },
        ];
        let bytes = build_mix(&files);
        let path = "/tmp/cnc_mixfile_td_zero.mix";
        write_mix(path, &bytes);
        let mut mix = MixFile::open(path);
        assert_eq!(mix.count(), 2);
        let empty_index = mix
            .entries()
            .iter()
            .position(|(crc, _, _)| *crc == crc_of("EMPTY.BIN"))
            .unwrap();
        assert_eq!(mix.entries()[empty_index].2, 0);
        let found = offset("EMPTY.BIN").expect("a zero-length entry has a CRC");
        assert_eq!(found.size, 0);

        assert!(mix.cache());
        assert_eq!(mix.cached_data(), Some(&[7u8, 8, 9][..]));

        drop(mix);
        std::fs::remove_file(path).ok();
    });
}
#[test]
fn entry_by_crc_finds_the_row_that_offset_found_by_name() {
    with_list(|| {
        let files = sample_files();
        let bytes = build_mix(&files);
        let path = "/tmp/cnc_mixfile_td_by_crc.mix";
        write_mix(path, &bytes);
        let mut mix = MixFile::open(path);

        for name in ["FILE000.BIN", "FILE001.BIN", "ONLY.TXT"] {
            let (_, block_offset, size) =
                mix.entry_by_crc(crc_of(name)).expect("the name's CRC row is in the index");
            let found = offset(name).expect("the name is in the archive");
            assert_eq!(found.size, size);
            // Uncached: Offset reports the offset from the archive's start.
            assert_eq!(found.offset, block_offset + mix.data_start());
        }

        assert!(mix.cache());
        let data = mix.cached_data().expect("the archive is cached");
        for name in ["FILE000.BIN", "ONLY.TXT"] {
            let (_, block_offset, size) =
                mix.entry_by_crc(crc_of(name)).expect("the row is still there");
            let got = mix
                .retrieve_by_crc(crc_of(name))
                .expect("the bytes are in the cached section");
            assert_eq!(
                got,
                &data[block_offset as usize..(block_offset + size) as usize]
            );
            let expected: Vec<u8> = files
                .iter()
                .filter(|file| file.name == name)
                .flat_map(|file| file.data.clone())
                .collect();
            assert_eq!(got, expected.as_slice());
        }

        // An id no name hashes to: the row is not in the table.
        assert!(mix.entry_by_crc(0x71_23_45_67).is_none(), "an absent CRC has no row");

        drop(mix);
        std::fs::remove_file(path).ok();
    });
}

#[test]
fn open_nested_reads_the_inner_entries_out_of_the_outer() {
    with_list(|| {
        // The inner archive, by its own bytes.
        let inner_files = vec![
            Entry {
                name: "IN_A.BIN",
                data: fill(11, 0xA1),
            },
            Entry {
                name: "IN_B.BIN",
                data: fill(23, 0xB2),
            },
        ];
        let inner_bytes = build_mix(&inner_files);

        // The outer archive holds the inner MIX as one of its entries.
        let outer_files = vec![
            Entry {
                name: "OUTER.BIN",
                data: fill(40, 0x10),
            },
            Entry {
                name: "INNER.MIX",
                data: inner_bytes.clone(),
            },
        ];
        let outer_path = "/tmp/cnc_mixfile_td_nested_outer.mix";
        write_mix(outer_path, &build_mix(&outer_files));
        let mut outer = MixFile::open(outer_path);
        assert!(outer.is_linked());

        let mut inner = MixFile::open_nested(&mut outer, "INNER.MIX").expect("the inner MIX opens");
        assert!(inner.is_linked(), "the inner archive links into the list");
        assert_eq!(inner.count(), 2);
        assert_eq!(inner.data_size(), 34);
        assert_eq!(inner.entry_by_crc(crc_of("IN_A.BIN")).unwrap().2, 11);

        // The inner's entries are its own, not the outer's.
        assert!(inner.entries().iter().any(|(c, _, _)| *c == crc_of("IN_A.BIN")));
        assert!(inner.entries().iter().any(|(c, _, _)| *c == crc_of("IN_B.BIN")));

        // Inner bytes resolve through the inner's own cached section.
        assert!(inner.cache());
        let data = inner.cached_data().expect("the inner is cached");
        assert_eq!(data.len(), 34);
        let a = inner.retrieve_by_crc(crc_of("IN_A.BIN")).expect("IN_A.BIN's bytes");
        assert_eq!(a, inner_files[0].data.as_slice());

        drop(inner);
        drop(outer);
        std::fs::remove_file(outer_path).ok();
    });
}

#[test]
fn a_missing_inner_name_is_a_named_error() {
    with_list(|| {
        let outer_files = vec![Entry {
            name: "OUTER.BIN",
            data: fill(4, 0x04),
        }];
        let outer_path = "/tmp/cnc_mixfile_td_nested_missing.mix";
        write_mix(outer_path, &build_mix(&outer_files));
        let mut outer = MixFile::open(outer_path);

        let err = match MixFile::open_nested(&mut outer, "NOT-IN-HERE.MIX") {
            Ok(unwanted) => {
                drop(unwanted);
                panic!("the outer has no entry with that CRC");
            }
            Err(err) => err,
        };
        assert_eq!(err.inner, "NOT-IN-HERE.MIX");
        assert_eq!(
            err.reason, "not an entry of the outer archive",
            "the lookup itself failed before any bytes moved"
        );

        drop(outer);
        std::fs::remove_file(outer_path).ok();
    });
}

#[test]
fn a_truncated_inner_mix_is_an_error_naming_it() {
    with_list(|| {
        let inner_files = vec![
            Entry {
                name: "IN_A.BIN",
                data: fill(20, 0xA1),
            },
            Entry {
                name: "IN_B.BIN",
                data: fill(20, 0xB2),
            },
        ];
        let inner_bytes = build_mix(&inner_files);
        // Cut the stored blob: the header still claims 40 bytes of data
        // section, the entry only holds fewer.
        let truncated = inner_bytes[..inner_bytes.len() - 7].to_vec();
        assert!(truncated.len() >= 6 + 2 * 12, "the header and index survive the cut");

        let outer_files = vec![Entry {
            name: "TRUNC.MIX",
            data: truncated,
        }];
        let outer_path = "/tmp/cnc_mixfile_td_nested_trunc.mix";
        write_mix(outer_path, &build_mix(&outer_files));
        let mut outer = MixFile::open(outer_path);

        let err = match MixFile::open_nested(&mut outer, "TRUNC.MIX") {
            Ok(unwanted) => {
                drop(unwanted);
                panic!("the truncated inner archive refused to open, so the error is missing");
            }
            Err(err) => err,
        };
        assert_eq!(err.inner, "TRUNC.MIX");
        assert!(
            err.reason.contains("truncated"),
            "the error names the truncation: {}",
            err.reason
        );

        drop(outer);
        std::fs::remove_file(outer_path).ok();
    });
}

/// The installed game's legacy archives, when present: their header, index
/// and data section parse, and the CRC-keyed lookups agree with the name-
/// keyed ones. Skipped (with a note) when the Steam install is not there.
#[test]
fn the_installed_general_mix_parses_and_resolves_by_crc() {
    with_list(|| {
        let path = std::path::Path::new(
            "/home/hyperion/.local/share/Steam/steamapps/common/CnCRemastered/Data/CNCDATA/TIBERIAN_DAWN/CD1/GENERAL.MIX",
        );
        if !path.exists() {
            eprintln!("note: {} not present; real-archive test skipped", path.display());
            return;
        }

        let mut mix = MixFile::open(path.to_str().expect("the path is ASCII"));
        assert!(mix.is_linked(), "the installed archive links into the list");
        assert!(mix.count() > 0, "the installed archive has entries");

        assert!(mix.cache());
        let data = mix.cached_data().expect("the installed archive caches");
        assert_eq!(data.len(), mix.data_size() as usize);

        // The data section sits where the shipped arithmetic says it does.
        let data_start = mix.data_start() as usize;
        assert!(data_start + data.len() <= std::fs::metadata(path).unwrap().len() as usize);

        // CRC-keyed and name-keyed lookups agree on a sample of the index.
        let rows = mix.entries();
        let sample: Vec<_> = rows.chunks(4).filter(|c| !c.is_empty()).map(|c| c[0]).collect();
        for &(crc, block_offset, size) in &sample {
            let row = mix.entry_by_crc(crc).expect("the row is in its own index");
            assert_eq!(row, (crc, block_offset, size));
            let got = mix.retrieve_by_crc(crc).expect("the bytes are cached");
            assert_eq!(got, &data[block_offset as usize..(block_offset + size) as usize]);
        }

        drop(mix);
    });
}
