//! File-level character encoding resolution, delegated to `sm-lyrics`.

pub use sm_lyrics::encoding::{
    EncodingSource, TextDecoder, decode_text_file, from_utf16, is_known_label,
};
