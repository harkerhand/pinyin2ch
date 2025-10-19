/// 拼音结构体，包含所有标准拼音音节
#[derive(Debug, Clone, PartialEq, Eq, Hash, Ord, PartialOrd)]
pub struct Pinyin {
    inner: String,
}

impl Pinyin {
    /// 判断一个字符串是否是合法的拼音（不带声调）
    pub fn is_pinyin<S: AsRef<str>>(s: S) -> bool {
        let s = s.as_ref();
        Pinyin::all()
            .binary_search_by(|p| p.as_str().cmp(s))
            .is_ok()
    }
    /// 返回所有标准拼音音节的有序列表
    pub fn all() -> Vec<Self> {
        let raw_pinyins = vec![
            "a", "ai", "an", "ang", "ao", "ba", "bai", "ban", "bang", "bao", "bei", "ben", "beng",
            "bi", "bian", "biao", "bie", "bin", "bing", "bo", "bu", "ca", "cai", "can", "cang",
            "cao", "ce", "cen", "ceng", "cha", "chai", "chan", "chang", "chao", "che", "chen",
            "cheng", "chi", "chong", "chou", "chu", "chua", "chuai", "chuan", "chuang", "chui",
            "chun", "chuo", "ci", "cong", "cou", "cu", "cuan", "cui", "cun", "cuo", "da", "dai",
            "dan", "dang", "dao", "de", "den", "deng", "di", "dian", "diao", "die", "ding", "diu",
            "dong", "dou", "du", "duan", "dui", "dun", "duo", "e", "en", "er", "fa", "fan", "fang",
            "fei", "fen", "feng", "fou", "fu", "ga", "gai", "gan", "gang", "gao", "ge", "gen",
            "geng", "gong", "gou", "gu", "gua", "guai", "guan", "guang", "gui", "gun", "guo", "ha",
            "hai", "han", "hang", "hao", "he", "hei", "hen", "heng", "hong", "hou", "hu", "hua",
            "huai", "huan", "huang", "hui", "hun", "huo", "ji", "jia", "jian", "jiang", "jiao",
            "jie", "jin", "jing", "jiong", "jiu", "ju", "juan", "jue", "jun", "ka", "kai", "kan",
            "kang", "kao", "ke", "ken", "keng", "kong", "kou", "ku", "kua", "kuai", "kuan",
            "kuang", "kui", "kun", "kuo", "la", "lai", "lan", "lang", "lao", "le", "lei", "leng",
            "li", "lian", "liang", "liao", "lie", "lin", "ling", "liu", "long", "lou", "lu",
            "luan", "lun", "luo", "lü", "lüe", "ma", "mai", "man", "mang", "mao", "me", "mei",
            "men", "meng", "mi", "mian", "miao", "mie", "min", "ming", "miu", "mo", "mou", "mu",
            "na", "nai", "nan", "nang", "nao", "ne", "nei", "nen", "neng", "ni", "nian", "niang",
            "niao", "nie", "nin", "ning", "niu", "nong", "nou", "nu", "nuan", "nuo", "nü", "nüe",
            "o", "ou", "pa", "pai", "pan", "pang", "pao", "pei", "pen", "peng", "pi", "pian",
            "piao", "pie", "pin", "ping", "po", "pou", "pu", "qi", "qia", "qian", "qiang", "qiao",
            "qie", "qin", "qing", "qiong", "qiu", "qu", "quan", "que", "qun", "ran", "rang", "rao",
            "re", "ren", "reng", "ri", "rong", "rou", "ru", "ruan", "rui", "run", "ruo", "sa",
            "sai", "san", "sang", "sao", "se", "sen", "seng", "sha", "shai", "shan", "shang",
            "shao", "she", "shen", "sheng", "shi", "shou", "shu", "shua", "shuai", "shuan",
            "shuang", "shui", "shun", "shuo", "si", "song", "sou", "su", "suan", "sui", "sun",
            "suo", "ta", "tai", "tan", "tang", "tao", "te", "teng", "ti", "tian", "tiao", "tie",
            "ting", "tong", "tou", "tu", "tuan", "tui", "tun", "tuo", "wa", "wai", "wan", "wang",
            "wei", "wen", "weng", "wo", "wu", "xi", "xia", "xian", "xiang", "xiao", "xie", "xin",
            "xing", "xiong", "xiu", "xu", "xuan", "xue", "xun", "ya", "yan", "yang", "yao", "ye",
            "yi", "yin", "ying", "yo", "yong", "you", "yu", "yuan", "yue", "yun", "za", "zai",
            "zan", "zang", "zao", "ze", "zei", "zen", "zeng", "zha", "zhai", "zhan", "zhang",
            "zhao", "zhe", "zhen", "zheng", "zhi", "zhong", "zhou", "zhu", "zhua", "zhuai",
            "zhuan", "zhuang", "zhui", "zhun", "zhuo", "zi", "zong", "zou", "zu", "zuan", "zui",
            "zun", "zuo",
        ];
        raw_pinyins
            .into_iter()
            .map(|s| Pinyin {
                inner: s.to_string(),
            })
            .collect()
    }
    pub fn as_str(&self) -> &str {
        &self.inner
    }

    /// 创建一个新的拼音实例（不进行合法性检查）
    pub fn new_uncheck<S: Into<String>>(s: S) -> Self {
        Pinyin { inner: s.into() }
    }

    pub fn new<S: Into<String>>(s: S) -> Result<Self, String> {
        s.into().try_into()
    }
}

impl AsRef<str> for Pinyin {
    fn as_ref(&self) -> &str {
        &self.inner
    }
}

impl TryInto<Pinyin> for &str {
    type Error = String;
    fn try_into(self) -> Result<Pinyin, Self::Error> {
        if !Pinyin::is_pinyin(self) {
            return Err(format!("'{}' 不是合法的拼音", self));
        }
        Ok(Pinyin {
            inner: self.to_string(),
        })
    }
}

impl TryInto<Pinyin> for String {
    type Error = String;
    fn try_into(self) -> Result<Pinyin, Self::Error> {
        if !Pinyin::is_pinyin(&self) {
            return Err(format!("'{}' 不是合法的拼音", self));
        }
        Ok(Pinyin { inner: self })
    }
}
