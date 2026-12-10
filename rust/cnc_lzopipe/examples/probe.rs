// Compress through the crate's own API, to see where the compression path goes.
//
//   cargo run -p cnc_lzopipe --example probe
use cnc_lzopipe::{CompControl, LzoPipe, SinkPipe};

fn main() {
    let mut data = Vec::new();
    let mut seed = 7u32;
    for _ in 0..600 {
        seed = seed.wrapping_mul(1103515245).wrapping_add(12345);
        match seed % 5 {
            0 | 1 => {
                for _ in 0..8 {
                    data.push((seed >> 16) as u8);
                }
            }
            2 => {
                for _ in 0..4 {
                    data.push((seed >> 24) as u8);
                }
            }
            3 => data.push((seed >> 8) as u8),
            _ => {
                if data.is_empty() {
                    data.push((seed >> 8) as u8);
                } else {
                    let back = ((seed >> 12) as usize) % data.len();
                    let n = 3 + (((seed >> 20) % 40) as usize);
                    for k in 0..n {
                        if back + k < data.len() {
                            data.push(data[back + k]);
                        }
                    }
                }
            }
        }
    }
    println!("data: {} bytes", data.len());

    let mut sink = SinkPipe::new();
    let mut pipe = LzoPipe::new(CompControl::Compress, 1024);
    pipe.attach_sink(&mut sink);
    println!("putting...");
    let put = pipe.put(&data);
    println!("put={put}");
    let flush = pipe.flush();
    println!("flush={flush}");
    let bytes = sink.collected();
    println!("sink={}", bytes.len());
    // The regression this guards: the compressor's dictionary was freed through
    // a shim that recursed into itself, so the path stack-overflowed instead of
    // producing these numbers.
    assert_eq!(put, 2391);
    assert_eq!(flush, 66);
    assert_eq!(bytes.len(), 2457);
}
