// Contract q7 P4: the K3 certificate of a negation leaf refuses the counterexample's forest.
#[test]
fn k3_naf_counterexample_rejected() {
    assert!(ckc_kernel::contract::k3_naf_counterexample());
}
