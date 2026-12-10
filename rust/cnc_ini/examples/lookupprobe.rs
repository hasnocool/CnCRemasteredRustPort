// A probe for the section-lookup divergence the asset dump found: does the
// translated `Section_Present` say yes to a section the file does not contain?

fn main() {
    let text = b"[Alpha]\r\nOne=1\r\nTwo=2\r\n\r\n[Beta]\r\nThree=3\r\n";
    let mut source = cnc_ini::SourceStraw::new(text.to_vec());
    let mut ini = cnc_ini::Ini::new();
    println!("load={}", ini.load(&mut source));
    println!("sections={}", ini.section_count());
    for name in ["Alpha", "Beta", "Gamma", "Zeta", "A", "Beta ", ""] {
        println!(
            "  [{:?}] present={} entries={}",
            name,
            ini.section_present(name),
            ini.entry_count(name)
        );
    }
    for (s, e) in [("Alpha", "One"), ("Alpha", "Nine"), ("Beta", "Three")] {
        println!(
            "  [{}].{} present={} string={:?} int={}",
            s,
            e,
            ini.is_present(s, Some(e)),
            ini.get_string(s, e, "?", 32),
            ini.get_int(s, e, -1)
        );
    }
}
