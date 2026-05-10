//! Smoke test: crate compiles and the marker type is constructible.

#[test]
fn marker_constructs() {
    let _ = sw_ibm1130_isa::Ibm1130;
}
