use super::Pinyin;
use rand::Rng;
#[test]
fn test_is_pinyin() {
    assert!(Pinyin::is_pinyin("pin"));
    assert!(!Pinyin::is_pinyin("yin123"));
    assert!(!Pinyin::is_pinyin("拼音"));
    assert!(!Pinyin::is_pinyin("pin-yin"));
}

#[test]
fn test_get_chars() {
    let pinyin = Pinyin::new("ma").unwrap();
    let chars = crate::ch_char::get_chars_level1(&pinyin);
    assert!(chars.iter().any(|c| c.as_ref() == "妈"));
}

#[test]
fn test_special_hyw() {
    let he_chars = crate::ch_char::get_chars_level1(&Pinyin::new("he").unwrap());
    let yi_chars = crate::ch_char::get_chars_level1(&Pinyin::new("yi").unwrap());
    let wei_chars = crate::ch_char::get_chars_level1(&Pinyin::new("wei").unwrap());
    let random_num = rand::rng().random_range(0..he_chars.len());
    let random_he = &he_chars[random_num];
    let random_num = rand::rng().random_range(0..yi_chars.len());
    let random_yi = &yi_chars[random_num];
    let random_num = rand::rng().random_range(0..wei_chars.len());
    let random_wei = &wei_chars[random_num];
    println!(
        "{}{}{}",
        random_he.as_ref(),
        random_yi.as_ref(),
        random_wei.as_ref()
    );
}
