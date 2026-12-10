//! How a file's text encoding is decided, held to the machine's decisions.
//!
//! The resolver is `sm-lyrics`', which `km-song` re-exports, and these tests came with it from the
//! code that used to live here. They stay on this side because what they pin is ours:
//! `A guessed Latin encoding needs the file's letters or its language behind it` in
//! `docs/decisions/songs.md`. A dependency bump that changes the answer fails here rather than
//! showing Portuguese as `vocę` on the screen.
//!
//! Encoding is tested at [`TextDecoder::resolve`] rather than through a file, which is
//! `docs/decisions/repository.md`'s rule. The bytes are written out rather than produced by an
//! encoder, so what is tested is the decision and not a round trip through `encoding_rs`.

use km_song::encoding::{EncodingSource, TextDecoder, decode_text_file, is_known_label};

/// `これは にほんご の もじ を よむ ため の みじかい ぶんしょう です`, in Shift-JIS, split the way a
/// file's lyric events are.
const JAPANESE_SHIFT_JIS: [&[u8]; 3] = [
    &[0x82, 0xb1, 0x82, 0xea, 0x82, 0xcd, 0x20],
    &[
        0x82, 0xc9, 0x82, 0xd9, 0x82, 0xf1, 0x82, 0xb2, 0x20, 0x82, 0xcc, 0x20, 0x82, 0xe0, 0x82,
        0xb6, 0x20, 0x82, 0xf0, 0x20, 0x82, 0xe6, 0x82, 0xde, 0x20,
    ],
    &[
        0x82, 0xbd, 0x82, 0xdf, 0x20, 0x82, 0xcc, 0x20, 0x82, 0xdd, 0x82, 0xb6, 0x82, 0xa9, 0x82,
        0xa2, 0x20, 0x82, 0xd4, 0x82, 0xf1, 0x82, 0xb5, 0x82, 0xe5, 0x82, 0xa4, 0x20, 0x82, 0xc5,
        0x82, 0xb7,
    ],
];

const JAPANESE_TEXT: &str = "これは にほんご の もじ を よむ ため の みじかい ぶんしょう です";

/// `příliš žluťoučký kůň úpěl ďábelské ódy`, in CP1250: the Czech pangram, so the sample is
/// Central European by every diacritic the code page adds rather than by one byte.
const CZECH_CP1250: [&[u8]; 3] = [
    &[0x70, 0xf8, 0xed, 0x6c, 0x69, 0x9a, 0x20],
    &[
        0x9e, 0x6c, 0x75, 0x9d, 0x6f, 0x75, 0xe8, 0x6b, 0xfd, 0x20, 0x6b, 0xf9, 0xf2, 0x20,
    ],
    &[
        0xfa, 0x70, 0xec, 0x6c, 0x20, 0xef, 0xe1, 0x62, 0x65, 0x6c, 0x73, 0x6b, 0xe9, 0x20, 0xf3,
        0x64, 0x79,
    ],
];

/// `Ой, то не вечер, то не вечер`, in Windows-1251.
const RUSSIAN_WINDOWS_1251: [&[u8]; 2] = [
    &[0xce, 0xe9, 0x2c, 0x20, 0xf2, 0xee, 0x20, 0xed, 0xe5, 0x20],
    &[
        0xe2, 0xe5, 0xf7, 0xe5, 0xf0, 0x2c, 0x20, 0xf2, 0xee, 0x20, 0xed, 0xe5, 0x20, 0xe2, 0xe5,
        0xf7, 0xe5, 0xf0,
    ],
];

/// `간주 나 의 사 랑 그 대 여 내 가 너 를`, in EUC-KR, a syllable to an event as Korean karaoke
/// files write it: the shape `chardetng` reads as windows-1251.
const KOREAN_EUC_KR: [&[u8]; 6] = [
    &[0xb0, 0xa3, 0xc1, 0xd6, 0x20],
    &[0xb3, 0xaa, 0x20, 0xc0, 0xc7, 0x20],
    &[0xbb, 0xe7, 0x20, 0xb6, 0xfb, 0x20],
    &[0xb1, 0xd7, 0x20, 0xb4, 0xeb, 0x20, 0xbf, 0xa9, 0x20],
    &[0xb3, 0xbb, 0x20, 0xb0, 0xa1, 0x20],
    &[0xb3, 0xca, 0x20, 0xb8, 0xa6, 0x20],
];

/// A sentence of each language in its legacy encoding, as a loose file with no language would
/// have it: Central European ones in CP1250, Turkish in CP1254, Baltic ones in CP1257.
const LATIN_FAMILIES: [(&str, &[u8], &str, &str); 9] = [
    (
        "pl",
        b"Za\xbf\xf3\xb3\xe6 g\xea\x9cl\xb9 ja\x9f\xf1, p\xf3jd\x9f\xbfe, ki\xf1 t\xea chmurno\x9c\xe6 w g\xb3\xb9b flaszy, p\xb3ynie Wis\xb3a",
        "windows-1250",
        "Zażółć gęślą jaźń, pójdźże, kiń tę chmurność w głąb flaszy, płynie Wisła",
    ),
    (
        "cs",
        b"P\xf8\xedli\x9a \x9elu\x9dou\xe8k\xfd k\xf9\xf2 \xfap\xecl \xef\xe1belsk\xe9 \xf3dy, j\xe1 jsem \x9a\x9dastn\xfd",
        "windows-1250",
        "Příliš žluťoučký kůň úpěl ďábelské ódy, já jsem šťastný",
    ),
    (
        "sk",
        b"K\xe0de\xbe \x9a\x9dastn\xfdch \xefat\xbeov u\xe8\xed pri \xfast\xed V\xe1hu m\xe5kveho ko\xf2a obhr\xfdza\x9d k\xf4ru",
        "windows-1250",
        "Kŕdeľ šťastných ďatľov učí pri ústí Váhu mĺkveho koňa obhrýzať kôru",
    ),
    (
        "ro",
        b"\xaatiu c\xe3 \xeen \xfeara mea sunt mun\xfei, p\xe3duri \xbai c\xe2mpii, a\xbaa e frumoas\xe3 \xfeara, a\xbateapt\xe3-m\xe3, iube\xbate-m\xe3",
        "windows-1250",
        "Ştiu că în ţara mea sunt munţi, păduri şi câmpii, aşa e frumoasă ţara, aşteaptă-mă, iubeşte-mă",
    ),
    (
        "hr",
        b"\xd0ur\xf0ica je \xe8ekala \xe6a\xe6u, \x9auma \x9au\x9ati, \x9euti cvijet, \x9eedna srna",
        "windows-1250",
        "Đurđica je čekala ćaću, šuma šušti, žuti cvijet, žedna srna",
    ),
    (
        "tr",
        b"A\xf0lama de\xf0mez hayat bu g\xf6zya\xfelar\xfdna, \xfeark\xfd s\xf6yle \xfd\xfe\xfdk i\xe7inde",
        "windows-1254",
        "Ağlama değmez hayat bu gözyaşlarına, şarkı söyle ışık içinde",
    ),
    (
        "lt",
        b"Lietuva, t\xebvyne m\xfbs\xf8, tu didvyri\xf8 \xfeeme, i\xf0 praeities tavo s\xfbn\xfbs te stipryb\xe6 semia, \xfei\xfbri, \xf0ird\xfeiai",
        "windows-1257",
        "Lietuva, tėvyne mūsų, tu didvyrių žeme, iš praeities tavo sūnūs te stiprybę semia, žiūri, širdžiai",
    ),
    (
        "lv",
        b"Dievs, sv\xe7t\xee Latviju, m\xfbsu d\xe2rgo t\xe7viju, vi\xf2\xf0 m\xee\xef\xe2 zem\xe7, \xf0alco\xf0ie me\xfei, zied\xe7t",
        "windows-1257",
        "Dievs, svētī Latviju, mūsu dārgo tēviju, viņš mīļā zemē, šalcošie meži, ziedēt",
    ),
    (
        "hu",
        b"\xc1rv\xedzt\xfbr\xf5 t\xfck\xf6rf\xfar\xf3g\xe9p, \xf6t sz\xe9p sz\xfbz l\xe1ny \xf5r\xfclt \xedr\xf3t ny\xfaz",
        "windows-1252",
        "Árvíztűrő tükörfúrógép, öt szép szűz lány őrült írót nyúz",
    ),
];

/// Western European sentences in Windows-1252, which no Latin family may take: in Windows-1250,
/// Portuguese `ã`, `õ`, `ê` and `à` are `ă`, `ő`, `ę` and `ŕ`, and Danish `æ`, `ø` and `å` are `ć`,
/// `ř` and `ĺ`, all letters Central European languages write.
const WESTERN: [(&str, &[u8]); 7] = [
    (
        "pt",
        b"Voc\xea n\xe3o imagina a loucura, cora\xe7\xe3o, s\xe3o l\xe1grimas de emo\xe7\xe3o, n\xe3o h\xe1 can\xe7\xe3o sem paix\xe3o, \xe0s vezes p\xf5e",
    ),
    (
        "es",
        b"\xbfD\xf3nde est\xe1s, coraz\xf3n? \xc9l baila sin parar, ma\xf1ana ser\xe1 otro d\xeda, \xa1qu\xe9 pasi\xf3n! la 1\xaa vez, el n\xba 2",
    ),
    (
        "fr",
        b"O\xf9 es-tu, mon c\x9cur? Je t'aimerai \xe0 jamais, \xe7a d\xe9\xe7oit, \xeatre l\xe0, No\xebl \xe0 Ch\xe2teau, s\x9cur, na\xefve",
    ),
    (
        "it",
        b"Perch\xe9 tu sei cos\xec, pi\xf9 bella che mai, citt\xe0 d'amore, verit\xe0, libert\xe0, perch\xe9 c'\xe8",
    ),
    (
        "de",
        b"\xdcber den Wolken mu\xdf die Freiheit wohl grenzenlos sein, sch\xf6n, M\xe4dchen, gr\xf6\xdfer, Gr\xfc\xdfe",
    ),
    (
        "da",
        b"K\xe6re s\xf8ster, p\xe5 \xf8en bl\xe6ser vinden, vi g\xe5r hjem til fjordens b\xf8lger, s\xe5 smukt",
    ),
    (
        "nb",
        b"\xc5, s\xe5 bl\xe5 er fjorden, og b\xf8lgene g\xe5r hjem til v\xe6ret p\xe5 \xf8ya, kj\xe6re s\xe6rlig",
    ),
];

/// The three encodings a loose file is read in only on the evidence of its letters.
const LATIN_FAMILY_NAMES: [&str; 3] = ["windows-1250", "windows-1254", "windows-1257"];

fn decode_all(decoder: &TextDecoder, samples: &[&[u8]]) -> String {
    samples.iter().map(|s| decoder.decode(s)).collect()
}

fn resolved(samples: &[&[u8]]) -> &'static str {
    TextDecoder::resolve(samples, None).name()
}

// --- before detection ----------------------------------------------------------------------------

#[test]
fn a_text_file_reads_the_same_in_every_encoding_an_editor_saves() {
    let words = "Olá, coração\nsegunda linha\n";
    let mut utf8_bom = b"\xEF\xBB\xBF".to_vec();
    utf8_bom.extend_from_slice(words.as_bytes());
    let mut utf16: Vec<u8> = vec![0xFF, 0xFE];
    utf16.extend(words.encode_utf16().flat_map(u16::to_le_bytes));
    let (legacy, _, _) = encoding_rs::WINDOWS_1252.encode(words);

    assert_eq!(decode_text_file(words.as_bytes()), words);
    assert_eq!(decode_text_file(&utf8_bom), words);
    assert_eq!(decode_text_file(&utf16), words);
    assert_eq!(decode_text_file(&legacy), words);
}

#[test]
fn a_text_file_ends_every_line_in_a_line_feed() {
    assert_eq!(
        decode_text_file(b"one\r\ntwo\rthree\n"),
        "one\ntwo\nthree\n"
    );
}

#[test]
fn ascii_and_valid_utf8_are_utf8_without_detection() {
    let decoder = TextDecoder::resolve(&[b"Hello ", b"world"], None);
    assert_eq!(decoder.source(), EncodingSource::Utf8);
    let text = "Sei que vou te amar, coração".as_bytes();
    let decoder = TextDecoder::resolve(&[text], None);
    assert_eq!(decoder.source(), EncodingSource::Utf8);
    assert_eq!(decoder.decode(text), "Sei que vou te amar, coração");
}

#[test]
fn a_declared_encoding_wins_even_over_a_confident_guess() {
    let decoder = TextDecoder::resolve(&["cção".as_bytes()], Some("windows-1252"));
    assert_eq!(decoder.source(), EncodingSource::Declared);
    assert_ne!(decoder.decode("cção".as_bytes()), "cção");

    let decoder = TextDecoder::resolve(&JAPANESE_SHIFT_JIS, Some("windows-1252"));
    assert_eq!(decoder.source(), EncodingSource::Declared);
    assert_ne!(decode_all(&decoder, &JAPANESE_SHIFT_JIS), JAPANESE_TEXT);
}

#[test]
fn an_unknown_declared_label_falls_through_to_the_normal_order() {
    let decoder = TextDecoder::resolve(&[b"plain"], Some("not-an-encoding"));
    assert_eq!(decoder.source(), EncodingSource::Utf8);
}

/// The label vocabulary is the standard's, and the near misses are what a person types: a
/// platform codepage name, or a hyphen where the standard has none.
#[test]
fn a_platform_codepage_name_is_not_always_a_standard_label() {
    for known in [
        "windows-1252",
        "cp1252",
        "Windows-1252",
        "Shift_JIS",
        "euc-kr",
        "windows-949",
    ] {
        assert!(is_known_label(known), "{known} should be a known label");
    }
    for unknown in ["cp-1252", "cp949", "Shift-JIS-2004", "not-an-encoding", ""] {
        assert!(!is_known_label(unknown), "{unknown} should not be a label");
    }
}

#[test]
fn malformed_and_empty_input_do_not_fail() {
    let decoded = TextDecoder::utf8().decode(&[b'a', 0xFF, b'b']);
    assert!(decoded.starts_with('a') && decoded.ends_with('b'));
    assert_eq!(TextDecoder::resolve(&[], None).decode(b""), "");
}

// --- another script ------------------------------------------------------------------------------

#[test]
fn japanese_lyrics_are_shift_jis_beside_ascii_track_names() {
    let decoder = TextDecoder::resolve(&JAPANESE_SHIFT_JIS, None);
    assert_eq!(decoder.name(), "Shift_JIS");
    assert_eq!(decoder.source(), EncodingSource::Detected);
    assert_eq!(decode_all(&decoder, &JAPANESE_SHIFT_JIS), JAPANESE_TEXT);

    // Every text payload goes to detection, and most are English track names.
    let mut samples: Vec<&[u8]> = vec![b"Soft Karaoke", b"Words", b"Melody", b"Bass", b"Drums"];
    samples.extend_from_slice(&JAPANESE_SHIFT_JIS);
    assert_eq!(resolved(&samples), "Shift_JIS");
}

#[test]
fn cyrillic_lyrics_are_windows_1251_with_or_without_a_latin_hint() {
    let decoder = TextDecoder::resolve(&RUSSIAN_WINDOWS_1251, None);
    assert_eq!(decoder.name(), "windows-1251");
    assert_eq!(
        decode_all(&decoder, &RUSSIAN_WINDOWS_1251),
        "Ой, то не вечер, то не вечер"
    );
    let hinted = TextDecoder::resolve_for_domain(&RUSSIAN_WINDOWS_1251, None, Some(b"pl"));
    assert_eq!(hinted.name(), "windows-1251");
}

#[test]
fn korean_lyrics_a_syllable_at_a_time_are_euc_kr() {
    let decoder = TextDecoder::resolve(&KOREAN_EUC_KR, None);
    assert_eq!(decoder.name(), "EUC-KR");
    assert_eq!(decoder.source(), EncodingSource::Detected);
    assert_eq!(
        decode_all(&decoder, &KOREAN_EUC_KR),
        "간주 나 의 사 랑 그 대 여 내 가 너 를 "
    );
}

/// A Japanese title with no kana or kanji beyond its brackets and spaces, beside a short one with a
/// few, still reads as Japanese: `「To Love You More」` and `『Xenogears』より「予感」`.
#[test]
fn a_short_japanese_title_stays_shift_jis() {
    let samples: [&[u8]; 2] = [
        b"\x81uTo Love You More\x81v",
        b"\x81wXenogears\x81x\x82\xe6\x82\xe8\x81u\x97\x5c\x8a\xb4\x81v",
    ];
    assert_eq!(resolved(&samples), "Shift_JIS");
    // A copyright sign before a letter is a GBK pair too, a symbol rather than a letter.
    assert_eq!(resolved(&[b"Copyright\xa9MEL SIBAYAN"]), "windows-1252");
}

/// Arrows, stars and other symbols outnumbering the kana and kanji do not make a file Latin:
/// `夢の続き` beside `↓VIB`, `→ベース ←ドラム` and `★☆★☆`.
#[test]
fn japanese_beside_more_symbols_than_letters_stays_shift_jis() {
    let samples: [&[u8]; 6] = [
        b"\x96\xb2\x82\xcc\x91\xb1\x82\xab",
        b"\x81\xabVIB \x81\xabVIB \x81\xabVIB",
        b"\x81\xaaVIB \x81\xaaVIB \x81\xaaVIB",
        b"\x81\xa8\x83x\x81[\x83X \x81\xa9\x83h\x83\x89\x83\x80",
        b"\x81\xabVIB \x81\xaaVIB \x81\xabVIB \x81\xaaVIB",
        b"\x81\x9a\x81\x99\x81\x9a\x81\x99",
    ];
    let decoder = TextDecoder::resolve(&samples, None);
    assert_eq!(decoder.name(), "Shift_JIS");
    assert_eq!(decoder.decode(samples[0]), "夢の続き");
}

/// One byte that is not valid Shift-JIS, in a file of clean Japanese, does not throw the file out.
#[test]
fn japanese_with_one_stray_byte_stays_shift_jis() {
    let mut samples: Vec<&[u8]> = JAPANESE_SHIFT_JIS.to_vec();
    samples.push(b"\xa0 ");
    samples.extend_from_slice(&JAPANESE_SHIFT_JIS);
    let decoder = TextDecoder::resolve(&samples, None);
    assert_eq!(decoder.name(), "Shift_JIS");
    assert_eq!(decode_all(&decoder, &JAPANESE_SHIFT_JIS), JAPANESE_TEXT);
}

/// Vietnamese in Windows-1258 is Latin script, but it stays Vietnamese:
/// `NHẠC HOA: HỒ SỨ ANH`, `PHƯƠNG UYÊN`, `BẠCH HẢI ĐƯỜNG`.
#[test]
fn vietnamese_in_windows_1258_stays_vietnamese() {
    let samples: [&[u8]; 5] = [
        b"NHA\xf2C HOA: H\xd4\xcc S\xdd\xec ANH",
        b"PH\xdd\xd5NG UY\xcaN",
        b"BA\xf2CH HA\xd2I \xd0\xdd\xd5\xccNG",
        // `Anh đã đi qua những con đường, người ơi`
        b"Anh \xf0a\xde \xf0i qua nh\xfd\xf5\xdeng con \xf0\xfd\xf5\xccng, ng\xfd\xf5\xcci \xf5i",
        // `Em về đâu, trời mưa trên phố`
        b"Em v\xea\xcc \xf0\xe2u, tr\xf5\xcci m\xfda tr\xean ph\xf4\xec",
    ];
    // `chardetng` needs a whole file to guess Windows-1258 unhinted, so a domain stands in for
    // one. What is tested is that the guess, once made, is not overruled as Latin.
    let decoder = TextDecoder::resolve_for_domain(&samples, None, Some(b"vn"));
    assert_eq!(decoder.name(), "windows-1258");
    assert!(decoder.decode(samples[1]).contains("PHƯƠNG"));
    // Too few of its letters is not Vietnamese: `põe` is `pơe` in Windows-1258.
    assert_eq!(resolved(&[b"p\xf5e"]), "windows-1252");
}

/// A rule of one character over and over is an ornament: `ÆÆÆ` is Hangul `팎` in EUC-KR.
#[test]
fn an_ornament_is_not_korean() {
    let samples: [&[u8]; 2] = [&[0xc6; 44], b"\xa91995 All Rights Reserved"];
    assert_eq!(resolved(&samples), "windows-1252");
}

/// Vietnamese in the VNI font encoding, a tone written as a letter after its vowel: every
/// character is a Central European letter in Windows-1250 (`ngaĚy`, `SYŢ`), but a capital after a
/// small letter is not where those languages write one.
#[test]
fn vietnamese_in_a_font_encoding_is_not_central_european() {
    let samples: [&[u8]; 2] = [
        b"SY\xde LU\xc2N \xde\xdd \xd0A\xde",
        b"M\xf4\xf2t nga\xccy anh nh\xf5\xec em, tr\xf4\xcci xanh m\xf4\xf2t nga\xccy, em nh\xf5\xec anh m\xe3i",
    ];
    assert!(!LATIN_FAMILY_NAMES.contains(&resolved(&samples)));
}

// --- the Latin families --------------------------------------------------------------------------

/// A file that names no language is read in its Central European, Turkish or Baltic encoding
/// where Windows-1252 reads its letters as no Western language writes them. Hungarian is the
/// exception: its `ő` and `ű` are Windows-1252's `õ` and `û`, which Portuguese and French write,
/// so it needs its language or a declared encoding.
#[test]
fn a_loose_latin_file_is_read_in_its_own_encoding() {
    for (language, bytes, encoding, text) in LATIN_FAMILIES {
        // ASCII track names beside the words, as a file has them.
        let samples: [&[u8]; 3] = [b"Words", bytes, b"Melody"];
        let decoder = TextDecoder::resolve(&samples, None);
        assert_eq!(decoder.name(), encoding, "{language}");
        if encoding != "windows-1252" {
            assert_eq!(decoder.source(), EncodingSource::Detected, "{language}");
            assert_eq!(decoder.decode(bytes), text, "{language}");
        }
    }
    let (_, hungarian, _, text) = LATIN_FAMILIES[8];
    let declared = TextDecoder::resolve(&[hungarian], Some("windows-1250"));
    assert_eq!(declared.decode(hungarian), text);
}

#[test]
fn central_european_lyrics_split_across_events_are_windows_1250() {
    let decoder = TextDecoder::resolve(&CZECH_CP1250, None);
    assert_eq!(decoder.name(), "windows-1250");
    assert_eq!(decoder.source(), EncodingSource::Detected);
    assert_eq!(
        decode_all(&decoder, &CZECH_CP1250),
        "příliš žluťoučký kůň úpěl ďábelské ódy"
    );
}

#[test]
fn western_european_lyrics_stay_windows_1252() {
    for (language, bytes) in WESTERN {
        let samples: [&[u8]; 3] = [b"Words", bytes, b"Don\x92t stop, it\xb4s you"];
        assert_eq!(resolved(&samples), "windows-1252", "{language}");
    }
    // An ornament around a title, `ŞŞŞ` in Windows-1250, is no evidence.
    let ornament: [&[u8]; 1] = [b"\xaa\xaa\xaa\xaa\xaa\xaaHeresy\xaa\xaa\xaa\xaa\xaa\xaa \xa91994"];
    assert_eq!(resolved(&ornament), "windows-1252");
}

/// The shapes `chardetng` reads wrongly without a hint, each of which used to reach the screen.
#[test]
fn latin_1_lyrics_chardetng_misreads_are_windows_1252() {
    // `você` and `não`, which it reads as windows-1250.
    let samples: [&[u8]; 3] = [b"Voc\xEA ", b"n\xE3o imagina ", b"a loucura de voc\xEA"];
    let decoder = TextDecoder::resolve(&samples, None);
    assert_eq!(decoder.name(), "windows-1252");
    assert_eq!(decoder.source(), EncodingSource::Fallback);
    assert_eq!(
        resolved(&[b"cora\xE7\xE3o ", b"n\xE3o se engana"]),
        "windows-1252"
    );
    // Spanish exclamations, which it can read as GBK punctuation.
    let samples: [&[u8]; 2] = [b"\xA1\xA1\xA1Boooomba!!! ", b"\xA1\xA1\xA1Seeexy!!!"];
    assert_eq!(resolved(&samples), "windows-1252");
    // Curly and acute apostrophes, which Windows-949 pairs with the letter after them.
    let samples: [&[u8]; 4] = [
        b"Let\x92s do it again, don\x92t stop ",
        b"I don\xB4t believe you\xB4re not the truth ",
        b"she\x92s the greatest, it\x92s yours, there\x92s no ",
        b"won\xB4t you, couldn\xB4t help, I\xB4d like, you\xB4ll ",
    ];
    assert_eq!(resolved(&samples), "windows-1252");
}

/// One Czech word in an English song is not enough to stand on.
#[test]
fn a_few_latin_letters_are_not_enough() {
    let samples: [&[u8]; 2] = [b"Dancing in the moonlight, ", b"Dvo\xf8\xe1k \x9e"];
    assert_eq!(resolved(&samples), "windows-1252");
}

// --- with a language ------------------------------------------------------------------------------

/// Hinted by the file's language, each is read right, even a line too short to be read unhinted.
#[test]
fn a_files_language_lets_its_latin_encoding_be_guessed() {
    let cases: [(&[u8], &[u8], &str, &str); 3] = [
        (
            b"pl",
            b"Gdzie strumyk p\xb3ynie z wolna, rozsiewa zio\xb3a maj, stokrotka ros\xb3a polna",
            "windows-1250",
            "Gdzie strumyk płynie z wolna, rozsiewa zioła maj, stokrotka rosła polna",
        ),
        (
            b"tr",
            b"A\xf0lama de\xf0mez hayat bu g\xf6zya\xfelar\xfdna, \xfeark\xfd s\xf6yle",
            "windows-1254",
            "Ağlama değmez hayat bu gözyaşlarına, şarkı söyle",
        ),
        (
            b"lt",
            b"Lietuva, t\xebvyne m\xfbs\xf8, tu didvyri\xf8 \xfeeme, i\xf0 praeities tavo s\xfbn\xfbs",
            "windows-1257",
            "Lietuva, tėvyne mūsų, tu didvyrių žeme, iš praeities tavo sūnūs",
        ),
    ];
    for (domain, bytes, encoding, text) in cases {
        let hinted = TextDecoder::resolve_for_domain(&[bytes], None, Some(domain));
        // `ł` is the same byte in windows-1250 and ISO-8859-2, and `chardetng` names the latter
        // for that line: either is right.
        let names = [encoding, "ISO-8859-2"];
        assert!(names.contains(&hinted.name()), "{}", hinted.name());
        assert_eq!(hinted.decode(bytes), text);
    }
}

#[test]
fn a_domain_of_latin_1_keeps_windows_1252() {
    let samples: [&[u8]; 3] = [b"Voc\xEA ", b"n\xE3o imagina ", b"a loucura de voc\xEA"];
    for domain in [&b"pt"[..], b"es", b"uk", b"xx"] {
        let decoder = TextDecoder::resolve_for_domain(&samples, None, Some(domain));
        assert_eq!(decoder.name(), "windows-1252");
    }
}
