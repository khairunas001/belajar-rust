use unsafe_ffi::{baca_byte, hitung_ffi, hitung_persegi};

#[test]
fn hitung_berfungsi() {
    assert_eq!(hitung_persegi(4), 16);
    assert_eq!(hitung_ffi(4), 16);
}

#[test]
fn baca_byte_dari_raw_ptr() {
    let data = vec![7u8; 4].into_boxed_slice();
    let ptr = data.as_ptr() as *const u8;
    assert_eq!(unsafe { baca_byte(ptr) }, 7);
}
