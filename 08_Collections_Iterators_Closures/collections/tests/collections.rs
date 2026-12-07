use collections::genap_doublen;

#[test]
fn iterasi_genap_doublen() {
    assert_eq!(genap_doublen(&[2, 4, 6]), vec![4, 8, 12]);
}
