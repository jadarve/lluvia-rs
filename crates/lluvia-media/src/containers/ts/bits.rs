pub(crate) fn read_u16(data: &bytes::Bytes, offset: usize) -> u16 {
    (data[offset] as u16) << 8 | data[offset + 1] as u16
}
