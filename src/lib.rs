use crate::pinyin::Pinyin;

pub mod ch_char;
pub mod map;
pub mod pinyin;

pub use ch_char::get_chars;

#[cfg(test)]
mod tests;
