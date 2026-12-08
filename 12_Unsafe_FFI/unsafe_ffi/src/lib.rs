/// Logika aman di Rust.
pub fn hitung_persegi(n: i32) -> i32 {
    n * n
}

/// FFI: fungsi C-style. `#[unsafe(no_mangle)]` menjaga nama `hitung_ffi` stabil.
#[unsafe(no_mangle)]
pub extern "C" fn hitung_ffi(n: i32) -> i32 {
    hitung_persegi(n)
}

/// Baca satu byte dari raw pointer (memakai unsafe block).
pub fn baca_byte(ptr: *const u8) -> u8 {
    unsafe { *ptr }
}
