use core::slice;
use core::str;

#[unsafe(no_mangle)]
pub fn bytes_to_str<'a>(ptr: *const u8, len: usize) -> Result<&'a str, str::Utf8Error> {
    unsafe {
        let bytes = slice::from_raw_parts(ptr, len);
        str::from_utf8(bytes)
    }
}
