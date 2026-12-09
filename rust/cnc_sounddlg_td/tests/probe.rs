use cnc_sounddlg_td::*;
#[test]
fn probe() {
    unsafe {
        cnc_sounddlg_td_record_reset();
        cnc_sounddlg_td_push_input(0x101B);
        let d = cnc_sounddlg_td_create();
        cnc_sounddlg_td_process(d);
        let r = &*cnc_sounddlg_td_record();
        eprintln!("add={} items={} tabs={}/{},{},{} freed={} inputs={} fancy={} visits={} clip={}",
            r.AddTailCalls, r.ItemCalls, r.TabsCalls, r.Tabs[0], r.Tabs[1], r.Tabs[2],
            r.FreedItems, r.InputCalls, r.FancyCalls, r.VisitCalls, r.ClipCalls);
        for i in 0..3.min(r.ItemCalls as usize) {
            let s = std::ffi::CStr::from_ptr(r.Items[i].text.as_ptr() as *const std::ffi::c_char);
            eprintln!("item{}={:?}", i, s);
        }
        eprintln!("add0 kind={} id={} x={} y={} w={} h={}",
            r.AddTail[0].this_kind, r.AddTail[0].this_id, r.AddTail[0].this_x,
            r.AddTail[0].this_y, r.AddTail[0].this_w, r.AddTail[0].this_h);
        cnc_sounddlg_td_destroy(d);
    }
}
