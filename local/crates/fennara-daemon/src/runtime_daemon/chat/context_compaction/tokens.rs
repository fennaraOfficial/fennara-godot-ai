const TOKEN_CHAR_APPROXIMATION: usize = 4;

pub(crate) fn estimate_text_tokens(text: &str) -> usize {
    estimate_byte_tokens(text.len())
}

pub(crate) fn estimate_byte_tokens(bytes: usize) -> usize {
    bytes.div_ceil(TOKEN_CHAR_APPROXIMATION)
}
