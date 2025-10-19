use crate::Pinyin;
use pinyin::to_pinyin_vec;

/// 汉字结构体，包含拼音和对应的汉字
#[derive(Debug, Clone, PartialEq, Eq, Hash, Ord, PartialOrd)]
pub struct ChChar {
    pub pinyin: Pinyin,
    pub char: String,
}

impl ChChar {
    /// 创建一个新的 ChChar 实例，带有拼音检查
    pub fn new<S: AsRef<str>>(pinyin: S, char: S) -> Option<ChChar> {
        let pinyin_str = pinyin.as_ref();
        if Pinyin::is_pinyin(pinyin_str) {
            Some(Self::new_uncheck(pinyin_str, char.as_ref()))
        } else {
            None
        }
    }

    /// 创建一个新的 ChChar 实例，不进行拼音合法性检查
    pub fn new_uncheck<S: Into<String>>(pinyin: S, char: S) -> ChChar {
        ChChar {
            pinyin: Pinyin::new_uncheck(pinyin),
            char: char.into(),
        }
    }

    /// 创建一个新的 ChChar 实例，从汉字自动推断拼音
    pub fn from_char<S: Into<String>>(char: S) -> ChChar {
        let char_str = char.into();
        let pinyin = to_pinyin_vec(char_str.as_str(), pinyin::Pinyin::plain)
            .get(0)
            .cloned()
            .unwrap_or("");
        ChChar {
            pinyin: Pinyin::new_uncheck(pinyin),
            char: char_str,
        }
    }
}

impl<T> From<T> for ChChar
where
    T: Into<String>,
{
    fn from(value: T) -> ChChar {
        let char = value.into();
        let pinyin = to_pinyin_vec(char.as_str(), pinyin::Pinyin::plain)
            .get(0)
            .cloned()
            .unwrap_or("");
        ChChar {
            pinyin: Pinyin::new_uncheck(pinyin),
            char,
        }
    }
}

impl AsRef<str> for ChChar {
    fn as_ref(&self) -> &str {
        &self.char
    }
}

#[cfg(feature = "level1")]
pub(crate) fn get_chars_level1(pinyin: &Pinyin) -> Vec<ChChar> {
    let map = crate::map::get_map_level1();
    map.get(pinyin).cloned().unwrap_or_default()
}

#[cfg(feature = "level2")]
pub(crate) fn get_chars_level2(pinyin: &Pinyin) -> Vec<ChChar> {
    let map = crate::map::get_map_level2();
    map.get(pinyin).cloned().unwrap_or_default()
}

#[cfg(feature = "level3")]
pub(crate) fn get_chars_level3(pinyin: &Pinyin) -> Vec<ChChar> {
    let map = crate::map::get_map_level3();
    map.get(pinyin).cloned().unwrap_or_default()
}

pub fn get_chars(pinyin: &Pinyin) -> Vec<ChChar> {
    let map = crate::map::get_map();
    map.get(pinyin).cloned().unwrap_or_default()
}
