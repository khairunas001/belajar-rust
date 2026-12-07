use ownership_demo::{kata_pertama, panjang, yang_lebih_panjang};

#[test]
fn borrow_keeps_owner() {
    let s = String::from("abc");
    assert_eq!(panjang(&s), 3);
    assert_eq!(s, "abc");
}

#[test]
fn longest_works() {
    assert_eq!(yang_lebih_panjang("ab", "abcd"), "abcd");
}

#[test]
fn slice_first_word() {
    assert_eq!(kata_pertama("hello world"), "hello");
}
