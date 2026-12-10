//! Parity tests for `cnc_ipx_td` (TIBERIANDAWN/IPX.CPP, shipped shape).
//! The shipped live body forwards `IPX_Initialise()` verbatim.

#[test]
fn spx_forwards_initialise_result() {
    cnc_ipx_td::initialise_reset();
    assert_eq!(cnc_ipx_td::ipx_spx_installed(), 0);
    assert_eq!(cnc_ipx_td::initialise_calls(), 1);
    cnc_ipx_td::set_initialise_result(1);
    assert_eq!(cnc_ipx_td::ipx_spx_installed(), 1);
    cnc_ipx_td::set_initialise_result(2);
    assert_eq!(unsafe { cnc_ipx_td::cnc_ipx_td_spx_installed() }, 2);
    assert_eq!(cnc_ipx_td::initialise_calls(), 3);
    cnc_ipx_td::initialise_reset();
    assert_eq!(cnc_ipx_td::initialise_calls(), 0);
}

#[test]
fn header_vocabulary_layout() {
    // IPXHEADER is 30 bytes of wire fields (2+2+1+1+4+6+2+4+6+2).
    assert_eq!(std::mem::size_of::<cnc_ipx_td::IPXHeaderType>(), 30);
    let h = cnc_ipx_td::IPXHeaderType::default();
    assert_eq!(h.DestNetworkNumber.len(), 4);
    assert_eq!(h.SourceNetworkNode.len(), 6);
}
