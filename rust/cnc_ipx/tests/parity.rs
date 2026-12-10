//! Parity tests for `cnc_ipx` (REDALERT/IPX.CPP, shipped WIN32 shape).
//! The differential harness pins the C++ side; here the shipped behaviour
//! is asserted directly: IPX/SPX reports not installed, always.

use cnc_ipx;

#[test]
fn spx_not_installed_shipped() {
    assert_eq!(cnc_ipx::ipx_spx_installed(), 0);
    assert_eq!(unsafe { cnc_ipx::cnc_ipx_spx_installed() }, 0);
}

#[test]
fn header_vocabulary_layout() {
    // IPXHEADER is 30 bytes of wire fields (2+2+1+1+4+6+2+4+6+2).
    assert_eq!(std::mem::size_of::<cnc_ipx::IPXHeaderType>(), 30);
    let h = cnc_ipx::IPXHeaderType::default();
    assert_eq!(h.DestNetworkNumber.len(), 4);
    assert_eq!(h.SourceNetworkNode.len(), 6);
}
