use cnc_bmp8::Bmp8;
fn main() {
    let mut b = Bmp8::new();
    let ok = b.init("/tmp/bmp8/tiny.bmp");
    eprintln!("init={}", ok);
    let reads = b.reads();
    for (i, r) in reads.iter().enumerate() {
        eprintln!("read {}: requested={} count={}", i, r.requested, r.count);
        if i == 1 {
            eprintln!("   bytes={:?}", &r.bytes[..r.count as usize]);
        }
    }
    if let Some(h) = b.dib_header() {
        eprintln!(
            "size={} width={} height={} planes={} bpp={} comp={} simg={} clr={}",
            h.size,
            h.width,
            h.height,
            h.planes,
            h.bit_count,
            h.compression,
            h.size_image,
            h.clr_used
        );
    }
    if let Some(p) = b.palette() {
        eprintln!(
            "pal version={} entries={} [0]={:?} [1]={:?}",
            p.version, p.entries, p.colors[0], p.colors[1]
        );
    }
}
