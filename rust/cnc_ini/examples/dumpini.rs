// Dump a parsed INI database as hex, one entry per line: the debugging twin of
// `cpp/harness/ini_diff.cpp` for a case only one side gets right.
//
//   cargo run -p cnc_ini --example dumpini -- <file>
use std::io::Read;

fn main() {
    let path = match std::env::args().nth(1) {
        Some(p) => p,
        None => {
            eprintln!("usage: dumpini <file>");
            std::process::exit(2);
        }
    };
    let mut bytes = Vec::new();
    std::fs::File::open(&path)
        .expect("open")
        .read_to_end(&mut bytes)
        .expect("read");

    let mut source = cnc_ini::SourceStraw::new(bytes);
    let mut ini = cnc_ini::Ini::new();
    println!("load={}", ini.load(&mut source));
    println!("sections={}", ini.section_count());
    for s in 0..ini.section_count() {
        // The section names come back through the entry index, which is the
        // only surface the original exposes.
        let mut name = None;
        for probe in 0..40 {
            let candidate = format!("probe{probe}");
            if ini.section_present(&candidate) {
                name = Some(candidate);
                break;
            }
        }
        let _ = name;
        break;
    }
    // Walk the file itself for section names, exactly as the harness does.
    let text = std::fs::read(&path).expect("read");
    let mut p = 0usize;
    while p < text.len() {
        while p < text.len() && text[p] != b'[' {
            p += 1;
        }
        if p >= text.len() {
            break;
        }
        p += 1;
        let start = p;
        while p < text.len() && text[p] != b']' && text[p] != b'\r' && text[p] != b'\n' {
            p += 1;
        }
        // The names are raw bytes on the wire: a lossy conversion would
        // replace every non-UTF-8 byte with U+FFFD and change what is looked
        // up. The generated code treats them as C strings, so the unchecked
        // conversion only says "these are the bytes the reader saw".
        let name = unsafe { std::str::from_utf8_unchecked(&text[start..p]) };
        if p < text.len() && text[p] == b']' {
            p += 1;
        }
        if name.is_empty() {
            continue;
        }
        if !ini.section_present_raw(name.as_bytes()) {
            continue;
        }
        let count = ini.entry_count_raw(name.as_bytes());
        println!("section [{}] entries={}", name, count);
        for e in 0..count {
            let entry = match ini.get_entry_raw(name.as_bytes(), e) {
                Some(e) => e,
                None => {
                    println!("  {e}: <no entry>");
                    continue;
                }
            };
            let value = ini.get_string_raw(name.as_bytes(), &entry, b"?", 512);
            println!(
                "  name={} value={}",
                entry
                    .iter()
                    .map(|b| format!("{b:02X}"))
                    .collect::<Vec<_>>()
                    .join(" "),
                value
                    .iter()
                    .map(|b| format!("{b:02X}"))
                    .collect::<Vec<_>>()
                    .join(" "),
            );
        }
    }
}
