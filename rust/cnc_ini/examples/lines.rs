// Dump the reader's line stream as hex, one line per record: the debugging twin
// of the C++ `Read_Line` loop for tracing a parse divergence to its line.
//
//   cargo run -p cnc_ini --example lines -- <file>
use std::io::Read;

fn main() {
    let path = match std::env::args().nth(1) {
        Some(p) => p,
        None => {
            eprintln!("usage: lines <file>");
            std::process::exit(2);
        }
    };
    let mut bytes = Vec::new();
    std::fs::File::open(&path)
        .expect("open")
        .read_to_end(&mut bytes)
        .expect("read");

    let mut source = cnc_ini::SourceStraw::new(bytes);
    let mut buf = vec![0u8; cnc_ini::MAX_LINE_LENGTH];
    let mut index = 0usize;
    loop {
        let (len, eof) = match cnc_ini::read_line(&mut source, &mut buf) {
            Some(v) => v,
            None => break,
        };
        println!(
            "{index} {} {}",
            len,
            buf[..len]
                .iter()
                .map(|b| format!("{b:02X}"))
                .collect::<Vec<_>>()
                .join(" ")
        );
        index += 1;
        if eof {
            break;
        }
    }
    eprintln!("{index} lines");
}
