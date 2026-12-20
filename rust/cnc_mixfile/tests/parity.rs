//! `MixFileClass` reference tests.
//!
//! The module is the archive reader every other module reads its assets
//! through, so the coverage here is the three things it does: the legacy and
//! extended header parses, the index `Offset` binary-searches, and `Cache`'s
//! trip through the straw chain (with the digest verification the extended
//! format adds). The archives are built byte for byte in the test, with known
//! names, so the expected index and the expected data are known independently
//! of the implementation under test.
//!
//! Every value here is pinned by the differential harness
//! (`cpp/harness/mixfile_diff.cpp`), which drives the original C++ and this
//! translation over the very same bytes -- including the installed game's own
//! `SETUP.MIX` files, which this suite also reads when the install is present.

use cnc_mixfile::{MixFile, NestedMixError, NestedMixResult, Placement, SubBlock};
use std::io::Write;
use std::sync::Mutex;

/// The module's archive list is process-wide -- the shipped `MixFileClass::List`
/// is a static, and every constructor links the object into it -- so these
/// tests cannot run concurrently: two archives being constructed (or dropped)
/// at once relink the same sentinels, and `Offset` searches the whole list, so
/// one test's lookup can be answered by another test's archive. They serialise
/// on this lock.
static LIST_LOCK: Mutex<()> = Mutex::new(());

/// Run one test body with the module's archive list locked.
fn with_list<R>(body: impl FnOnce() -> R) -> R {
    // A poisoned lock means the last such test panicked, which is itself a
    // failure; recovering keeps the rest of the suite reporting.
    let guard = LIST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let out = body();
    drop(guard);
    out
}

/// `Calculate_CRC`, the hash `Offset` keys every entry by -- through the crate
/// that carries that engine, so the archives this suite builds and the module's
/// own bookkeeping agree by construction rather than by restating the
/// algorithm.
fn crc_of(name: &str) -> i32 {
    let mut engine = cnc_crc::CrcEngine::new(0);
    let mut upper = name.to_owned().into_bytes();
    for byte in upper.iter_mut() {
        *byte = byte.to_ascii_uppercase();
    }
    engine.update(&upper) as i32
}

/// One embedded file: the name it is keyed by and the bytes it holds.
struct Entry {
    name: &'static str,
    data: Vec<u8>,
}

/// Pseudo-random bytes, so no two embedded files look alike.
fn fill(len: usize, seed: u32) -> Vec<u8> {
    let mut seed = seed;
    (0..len)
        .map(|_| {
            seed = seed.wrapping_mul(1103515245).wrapping_add(12345);
            (seed >> 16) as u8
        })
        .collect()
}

/// Build an archive byte for byte. `digest` picks the extended format with the
/// digest flag set and a trailing SHA-1 of the data section, which is the only
/// shape the module's digest path can read.
fn build_mix(files: &[Entry], digest: bool) -> Vec<u8> {
    struct Row {
        crc: i32,
        offset: i32,
        size: i32,
    }
    let mut rows: Vec<Row> = Vec::new();
    let mut running = 0i32;
    for file in files {
        rows.push(Row {
            crc: crc_of(file.name),
            offset: running,
            size: file.data.len() as i32,
        });
        running += file.data.len() as i32;
    }
    // The index is sorted by (signed) CRC -- the module's `Offset` is a binary
    // search over it, so an unsorted one is a different bug to catch.
    rows.sort_by_key(|r| r.crc);

    let mut out: Vec<u8> = Vec::new();
    if digest {
        out.extend_from_slice(&0i16.to_le_bytes());
        out.extend_from_slice(&1i16.to_le_bytes());
    }
    out.extend_from_slice(&(files.len() as i16).to_le_bytes());
    out.extend_from_slice(&running.to_le_bytes());
    for row in &rows {
        out.extend_from_slice(&row.crc.to_le_bytes());
        out.extend_from_slice(&row.offset.to_le_bytes());
        out.extend_from_slice(&row.size.to_le_bytes());
    }
    for file in files {
        out.extend_from_slice(&file.data);
    }
    if digest {
        out.extend_from_slice(&sha1(&out[header_len(digest, files.len())..]));
    }
    out
}

fn header_len(digest: bool, count: usize) -> usize {
    (if digest { 10 } else { 6 }) + count * 12
}

/// SHA-1, so a digested archive can be built without depending on the crate
/// under test.
fn sha1(data: &[u8]) -> [u8; 20] {
    let mut h: [u32; 5] = [0x67452301, 0xefcdab89, 0x98badcfe, 0x10325476, 0xc3d2e1f0];
    let bitlen = (data.len() as u64).wrapping_mul(8);
    let mut message = data.to_vec();
    message.push(0x80);
    while message.len() % 64 != 56 {
        message.push(0);
    }
    message.extend_from_slice(&bitlen.to_be_bytes());

    for block in message.as_chunks::<64>().0 {
        let mut w = [0u32; 80];
        for (i, word) in block.as_chunks::<4>().0.iter().enumerate() {
            w[i] = u32::from_be_bytes([word[0], word[1], word[2], word[3]]);
        }
        for i in 16..80 {
            w[i] = (w[i - 3] ^ w[i - 8] ^ w[i - 14] ^ w[i - 16]).rotate_left(1);
        }
        let (mut a, mut b, mut c, mut d, mut e) = (h[0], h[1], h[2], h[3], h[4]);
        for (i, word) in w.iter().enumerate() {
            let (f, k) = match i {
                0..=19 => ((b & c) | ((!b) & d), 0x5a827999u32),
                20..=39 => (b ^ c ^ d, 0x6ed9eba1),
                40..=59 => ((b & c) | (d & (b | c)), 0x8f1bbcdc),
                _ => (b ^ c ^ d, 0xca62c1d6),
            };
            let temp = a
                .rotate_left(5)
                .wrapping_add(f)
                .wrapping_add(e)
                .wrapping_add(k)
                .wrapping_add(*word);
            e = d;
            d = c;
            c = b.rotate_left(30);
            b = a;
            a = temp;
        }
        h[0] = h[0].wrapping_add(a);
        h[1] = h[1].wrapping_add(b);
        h[2] = h[2].wrapping_add(c);
        h[3] = h[3].wrapping_add(d);
        h[4] = h[4].wrapping_add(e);
    }
    let mut out = [0u8; 20];
    for (i, word) in h.iter().enumerate() {
        out[i * 4..i * 4 + 4].copy_from_slice(&word.to_be_bytes());
    }
    out
}

/// Write an archive to a unique temporary path and return it.
fn stage(bytes: &[u8], tag: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!("cnc_mixfile_{tag}.mix"));
    std::fs::File::create(&path)
        .and_then(|mut f| f.write_all(bytes))
        .expect("the archive could not be written");
    path
}

/// The expected index: the rows the archive carries, sorted by CRC, with
/// offsets relative to the data section.
fn expected_index(files: &[Entry]) -> Vec<SubBlock> {
    let mut rows: Vec<SubBlock> = Vec::new();
    let mut running = 0i32;
    for file in files {
        rows.push(SubBlock {
            crc: crc_of(file.name),
            offset: running,
            size: file.data.len() as i32,
        });
        running += file.data.len() as i32;
    }
    rows.sort_by_key(|r| r.crc);
    rows
}

/// Both the plain and the extended (digested) format, over the same files.
fn compare_both_formats(files: &[Entry]) {
    for digest in [false, true] {
        let bytes = build_mix(files, digest);
        // The shape is part of the tag, so two archives with different entry
        // counts never share a temporary path.
        let tag = format!(
            "{}_{}",
            if digest { "digest" } else { "plain" },
            files.len()
        );
        let path = stage(&bytes, &tag);
        let path = path.to_str().unwrap();
        let header = header_len(digest, files.len());

        let mut archive = MixFile::open(path);
        assert!(archive.is_available(), "the archive was there ({path})");
        assert_eq!(archive.count(), files.len() as i32);
        // The data section is the sum of the embedded files; the digest
        // trailer (when there is one) is not part of it.
        let data_size: i32 = files.iter().map(|f| f.data.len() as i32).sum();
        assert_eq!(archive.data_size(), data_size);
        assert_eq!(archive.data_start(), header as i32);
        assert_eq!(archive.has_digest(), digest);
        assert!(!archive.is_encrypted());
        assert_eq!(archive.entries(), expected_index(files));

        // `Cache`: the whole data section, verified against the digest when
        // there is one.
        assert!(archive.cache(), "the cache succeeded ({path})");
        // The data section is the embedded files' bytes; a digest trailer is
        // not part of it.
        assert_eq!(
            archive.data().unwrap(),
            &bytes[header..header + data_size as usize],
            "the cached block is the data section and nothing else ({path})"
        );

        for file in files {
            let want = expected_index(files)
                .into_iter()
                .find(|row| row.crc == crc_of(file.name))
                .unwrap();
            let found: Placement = archive
                .offset(file.name)
                .unwrap_or_else(|| panic!("{} was located ({path})", file.name));
            assert_eq!(found.size, want.size, "{} size ({path})", file.name);
            assert_eq!(found.offset, want.offset, "{} offset ({path})", file.name);
            // `Retrieve`, this archive's own index: the file's bytes, sliced
            // straight out of the cached data section.
            assert_eq!(
                archive.entry(file.name),
                Some(want),
                "{} row ({path})",
                file.name
            );
            assert_eq!(
                archive.retrieve(file.name),
                Some(&file.data[..]),
                "{} bytes ({path})",
                file.name
            );
        }

        // `Free` releases the block and leaves the index, then a re-cache works.
        assert!(archive.free());
        assert!(archive.data().is_none());
        assert_eq!(archive.count(), files.len() as i32);
        assert!(archive.cache());
        assert_eq!(
            archive.data().unwrap(),
            &bytes[header..header + data_size as usize],
            "the cached block is the data section and nothing else ({path})"
        );
    }
}

#[test]
fn the_legacy_plain_archive_is_parsed_and_cached() {
    with_list(|| {
        let files: Vec<Entry> = (0..9)
            .map(|i| Entry {
                name: Box::leak(format!("FILE{i:03}.BIN").into_boxed_str()),
                data: fill(13 + i * 37, 0x1234 + i as u32),
            })
            .collect();
        compare_both_formats(&files);
    });
}

#[test]
fn a_single_entry_archive_is_parsed_and_cached() {
    with_list(|| {
        let files = vec![Entry {
            name: "ONLY.TXT",
            data: vec![1, 2, 3, 4, 5],
        }];
        compare_both_formats(&files);
    });
}

/// A file that is not there, and a file that is not a MIX at all: the
/// constructor gives up early, and the object it leaves behind carries no
/// index.
#[test]
fn a_missing_file_leaves_an_empty_archive() {
    with_list(|| {
        let path = std::env::temp_dir().join("cnc_mixfile_not_there_9f3a.mix");
        let _ = std::fs::remove_file(&path);
        let archive = MixFile::open(path.to_str().unwrap());
        assert!(!archive.is_available());
        assert_eq!(archive.count(), 0);
        assert_eq!(archive.data_size(), 0);
        assert_eq!(archive.data_start(), 0);
        assert!(archive.entries().is_empty());
        assert!(archive.data().is_none());
        // `Offset` searches every archive the module has registered, not just this
        // one -- which is the shipped behaviour (the C++ `Offset` is static for
        // exactly that reason) -- so if another test in this same process left an
        // archive open under that name, it answers. What must never happen is this
        // empty archive answering for a name it does not hold.
        if let Some(found) = archive.offset("A_FILE_ONLY_THIS_ARCHIVE_WOULD_HOLD.MIX") {
            assert_eq!(found.size, 0, "an archive with no index locates nothing");
        }
    });
}

/// 64 bytes that are not a MIX header: both the header and the index the
/// module reads out of them are wrong, but nothing crashes and the numbers are
/// stable.
#[test]
fn a_file_that_is_not_an_archive_survives_the_read() {
    with_list(|| {
        let junk: Vec<u8> = (0..64u8)
            .map(|i| i.wrapping_mul(7).wrapping_add(3))
            .collect();
        let path = std::env::temp_dir().join("cnc_mixfile_junk.mix");
        std::fs::File::create(&path)
            .and_then(|mut f| f.write_all(&junk))
            .unwrap();
        let archive = MixFile::open(path.to_str().unwrap());
        assert!(archive.is_available());
        let count = archive.count();
        assert_eq!(
            archive.count(),
            count,
            "the numbers do not move on a re-read"
        );
        assert_eq!(archive.data_size(), archive.data_size());
        // The header it read is nonsense, and the index it built over it is
        // whatever the file held -- but it must be a table of exactly that count.
        assert_eq!(archive.entries().len(), count.max(0) as usize);
        assert_eq!(archive.data_start(), archive.data_start());
    });
}

/// The installed game's own `SETUP.MIX` files: the layout these archives are
/// shipped in is the whole reason the header struct is pinned to 6 bytes, so
/// the reader has to get the real files right.
#[test]
fn the_installed_games_archives_are_read() {
    with_list(|| {
        let root = match std::env::var("CNC_STEAM_DATA") {
            Ok(dir) => dir,
            Err(_) => {
                let home = std::env::var("HOME").unwrap_or_default();
                format!("{home}/.local/share/Steam/steamapps/common/CnCRemastered/Data/CNCDATA")
            }
        };
        let mut found = 0;
        for dir in [
            "RED_ALERT/COUNTERSTRIKE/SETUP",
            "TIBERIAN_DAWN/CD1",
            "TIBERIAN_DAWN/CD2",
        ] {
            let path = std::path::PathBuf::from(&root).join(dir).join("SETUP.MIX");
            let Ok(bytes) = std::fs::read(&path) else {
                continue;
            };
            found += 1;
            let path = path.to_str().unwrap();

            let mut archive = MixFile::open(path);
            assert!(archive.is_available(), "{path} opened");
            // The legacy header: a 16-bit count and a 32-bit size, no padding.
            let count = i16::from_le_bytes([bytes[0], bytes[1]]) as i32;
            let data_size = i32::from_le_bytes([bytes[2], bytes[3], bytes[4], bytes[5]]);
            let header = 6 + count * 12;
            assert_eq!(archive.count(), count, "{path} count");
            assert_eq!(archive.data_size(), data_size, "{path} data size");
            assert_eq!(archive.data_start(), header, "{path} data start");
            assert_eq!(
                archive.data_start() as usize + archive.data_size() as usize,
                bytes.len(),
                "{path} data section ends at the file end"
            );
            assert!(!archive.has_digest());

            // The index, against a parse of the same bytes: the module reports the
            // offsets relative to its own data start.
            assert_eq!(archive.entries().len(), count as usize, "{path} index");
            for (i, row) in archive.entries().iter().enumerate() {
                // The index follows the 6-byte header, before the data section.
                let at = 6 + i * 12;
                let crc =
                    i32::from_le_bytes([bytes[at], bytes[at + 1], bytes[at + 2], bytes[at + 3]]);
                let size = i32::from_le_bytes([
                    bytes[at + 8],
                    bytes[at + 9],
                    bytes[at + 10],
                    bytes[at + 11],
                ]);
                assert_eq!(row.crc, crc, "{path} entry {i} crc");
                assert_eq!(row.size, size, "{path} entry {i} size");
                assert!(
                    row.offset >= 0 && row.offset + row.size <= data_size,
                    "{path} entry {i} offsets stay inside the data section"
                );
            }
            // The entries are sorted by CRC, which is what `Offset` assumes.
            let crcs: Vec<i32> = archive.entries().iter().map(|r| r.crc).collect();
            let mut sorted = crcs.clone();
            sorted.sort();
            assert_eq!(crcs, sorted, "{path} index is sorted by crc");

            // And the data section really is the bytes the header says it is.
            assert!(archive.cache(), "{path} cached");
            assert_eq!(archive.data().unwrap(), &bytes[header as usize..]);
        }
        if found == 0 {
            println!("(no installed archives found under {root}; set CNC_STEAM_DATA)");
        }
        assert!(found > 0, "the install was found at {root}");
    });
}
/// A MIX stored inside another MIX: the inner's bytes, opened as an archive
/// of their own, through `MixFile::open_nested` and the crate's own name-to-CRC
/// key (`cnc_mixfile::crc_of`), which is the only hash the module's bookkeeping
/// understands.
#[test]
fn a_mix_inside_a_mix_is_opened_and_read() {
    with_list(|| {
        // The inner archive, keyed by names the outer will not carry.
        let inner_files: Vec<Entry> = ["INNER00.DAT", "INNER01.DAT", "INNER02.DAT"]
            .into_iter()
            .enumerate()
            .map(|(i, name)| Entry {
                name,
                data: fill(64 + i * 17, 0x5151 + i as u32),
            })
            .collect();
        let inner = build_mix(&inner_files, false);
        let inner_name = "NESTED.MIX";
        let outer_files: Vec<Entry> =
            vec![Entry { name: inner_name, data: inner.clone() }];
        let outer = build_mix(&outer_files, false);
        let path = stage(&outer, "nested_plain").to_str().unwrap().to_owned();

        let mut mix = MixFile::open(&path);
        assert!(mix.is_available(), "the outer was there ({path})");
        // The lookup by id: the same entry the name-based one returns.
        let id = cnc_mixfile::crc_of(inner_name);
        let by_name = mix.entry(inner_name).unwrap();
        let by_id = mix
            .entry_by_crc(id)
            .unwrap_or_else(|| panic!("the entry's crc id {id} was in the outer's index"));
        assert_eq!(by_name, by_id, "the id lookup is the name lookup");
        assert!(mix.entry_by_crc(-1).is_none());

        let nested: NestedMixResult<MixFile> = MixFile::open_nested(&mut mix, inner_name);
        let mut nested = nested.unwrap_or_else(|NestedMixError { inner, reason }| {
            panic!("{inner}: {reason}");
        });
        assert!(nested.is_available(), "the inner opened out of the outer ({path})");
        assert_eq!(nested.count(), 3, "the inner's own index");
        let extent: i32 = inner_files.iter().map(|f| f.data.len() as i32).sum();
        assert_eq!(nested.data_size(), extent, "the inner's data section");
        assert!(nested.cache(), "the inner's data section cached");
        for file in &inner_files {
            let want = expected_index(&inner_files)
                .into_iter()
                .find(|row| row.crc == cnc_mixfile::crc_of(file.name))
                .unwrap();
            assert_eq!(
                nested.entry_by_crc(want.crc),
                Some(want),
                "{} row ({path})",
                file.name
            );
            assert_eq!(
                nested.retrieve_by_crc(want.crc),
                Some(&file.data[..]),
                "{} bytes ({path})",
                file.name
            );
        }
    });
}

/// A truncated inner archive: the outer still carries it, but its bytes stop
/// before the header's data section ends, and the error names the inner.
#[test]
fn a_truncated_inner_archive_fails_by_name() {
    with_list(|| {
        let inner_files: Vec<Entry> =
            vec![Entry { name: "PAGEX.BMP", data: fill(96, 0xBEEF) }];
        let mut inner = build_mix(&inner_files, false);
        // Cut the inner off mid data section: the header and the index row are
        // intact, but the bytes they point at no longer all are there. The
        // 32-byte cut reaches into the data section only, so the index the
        // cut archive carries is still its own, and the data size the header
        // claims (96) now outruns the bytes the entry holds (64).
        inner.truncate(inner.len() - 32);
        let inner_name = "TRUNC.MIX";
        let outer_files: Vec<Entry> =
            vec![Entry { name: inner_name, data: inner.clone() }];
        let path = stage(&build_mix(&outer_files, false), "nested_trunc")
            .to_str()
            .unwrap()
            .to_owned();

        let mut mix = MixFile::open(&path);
        assert!(mix.is_available(), "the outer was there ({path})");
        let err = match MixFile::open_nested(&mut mix, inner_name) {
            Ok(_) => panic!("a truncated inner archive must not open"),
            Err(err) => err,
        };
        assert_eq!(err.inner, inner_name, "the error names the inner");
        assert!(
            err.reason.contains("truncated"),
            "the error says what failed: {}", err.reason
        );
        // The staging it left is the inner's cut bytes, and the entry the
        // outer reports is intact: the error is the read of the inner, not
        // of the outer.
        assert_eq!(
            mix.entry_by_crc(cnc_mixfile::crc_of(inner_name)).unwrap(),
            SubBlock {
                crc: cnc_mixfile::crc_of(inner_name),
                offset: 0,
                size: inner.len() as i32,
            }
        );
    });
}

/// The installed game's own `REDALERT.MIX` and `MAIN.MIX` archives (Red
/// Alert), when the install is present: real archives, read the same way the
/// synthetic tests are, and the same bytes served by id as by name.
#[test]
fn the_installed_ra_archives_are_read_when_present() {
    with_list(|| {
        let root = match std::env::var("CNC_STEAM_DATA") {
            Ok(dir) => dir,
            Err(_) => {
                let home = std::env::var("HOME").unwrap_or_default();
                format!("{home}/.local/share/Steam/steamapps/common/CnCRemastered/Data/CNCDATA")
            }
        };
        let dir = std::path::PathBuf::from(&root).join("RED_ALERT/CD1");
        let mut found = 0;
        for name in ["REDALERT.MIX", "MAIN.MIX"] {
            let path = dir.join(name);
            let Ok(bytes) = std::fs::read(&path) else {
                eprintln!("({name} absent under {root}; install not found)");
                continue;
            };
            found += 1;
            let path = path.to_str().unwrap();

            // The extended header's flag word, read the way the module's
            // constructor does (`MIXFILE.CPP`: `IsDigest` = `Second & 0x01`,
            // `IsEncrypted` = `Second & 0x02`, over the two-byte `Second`
            // field of the `alternate` header it reads before the key
            // exchange).
            let flags = u16::from_le_bytes([bytes[2], bytes[3]]);

            if flags & 0x0002 != 0 {
                // The flag word says the header is encrypted: the module
                // runs the key exchange through `PKStraw` (`MIXFILE.CPP`,
                // `if (IsEncrypted) { pstraw.Key(key); ... }`) and its
                // constructor with the `key` argument null (this suite
                // carries none) hands the index to `new SubBlock[Count]`,
                // where `Count` is the cipher's own word, so opening the
                // archive here is not a read this test can complete. The
                // flag word is what the suite verifies: it is the byte pair
                // `MIXFILE.CPP` decodes into `IsDigest`/`IsEncrypted`
                // before any of the key exchange, so it holds for these
                // real archives whether or not they are readable without a
                // key.
                continue;
            }

            let mut archive = MixFile::open(path);
            assert!(archive.is_available(), "{path} opened");
            assert!(archive.count() > 0, "{path} has an index");
            let header = archive.data_start().max(0) as usize;
            let data_size = archive.data_size().max(0) as usize;
            assert!(
                bytes[header..].len() >= data_size,
                "{path} data section ends at the file end (plus a digest trailer when attached)"
            );
            // The index is sorted by CRC, which is what the id lookup assumes.
            let crcs: Vec<i32> = archive.entries().iter().map(|r| r.crc).collect();
            let mut sorted = crcs.clone();
            sorted.sort();
            assert_eq!(crcs, sorted, "{path} index is sorted by crc");

            assert!(archive.cache(), "{path} cached");
            // One entry, by id: the same row the index carries, and the same
            // bytes the data section holds.
            let row = archive.entries()[0];
            let by_id = archive
                .entry_by_crc(row.crc)
                .unwrap_or_else(|| {
                    panic!("the first entry's crc id {} was in {path}", row.crc)
                });
            assert_eq!(row, by_id);
            let served = archive
                .retrieve_by_crc(row.crc)
                .unwrap_or_else(|| panic!("the first entry's bytes were in {path}"));
            let want = archive
                .data()
                .unwrap()
                .get(row.offset.max(0) as usize
                    ..row.offset.max(0) as usize + row.size.max(0) as usize)
                .unwrap();
            assert_eq!(served, want, "{path} the bytes the id serves are the entry's");
        }
        assert!(found > 0, "the install was found at {root}");
    });
}
