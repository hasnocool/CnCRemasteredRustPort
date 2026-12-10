fn main() {
    use cnc_ini::{Ini, SinkPipe};
    let mut ini = Ini::new();
    println!("s={}", ini.put_string("Net", "IP", "10.0.0.1"));
    println!("i={}", ini.put_int("Net", "Port", 1234, 0));
    println!("b={}", ini.put_bool("Net", "Use", true));
    let mut sink = SinkPipe::new(4096);
    let n = ini.save(&mut sink);
    let s = sink.stored().to_vec();
    println!("saved={} bytes: {:?}", n, String::from_utf8_lossy(&s));
    let mut reread = Ini::new();
    let mut src = cnc_ini::SourceStraw::new(s.clone());
    println!("load={}", reread.load(&mut src));
    println!(
        "port={} ip={:?}",
        reread.get_int("Net", "Port", -1),
        reread.get_string("Net", "IP", "?", 32)
    );
}
