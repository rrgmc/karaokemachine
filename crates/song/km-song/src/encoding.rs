//! Deciding what character set a file's lyrics are in.
//!
//! Karaoke MIDI files carry no encoding declaration, and real-world ones are routinely Shift-JIS,
//! CP949, CP874, GB18030 or CP1252. Guessing per event gives inconsistent results within one song,
//! so the decision is made **once per file** from every lyric byte it contains, then applied
//! uniformly.
//!
//! Rendering non-Latin scripts is deferred (see `docs/ARCHITECTURE.md`), but decoding them correctly
//! is nearly free and keeps the stored data right for when rendering catches up.
//!
//! **`chardetng`'s guess is taken only where it changes the script, or where the evidence for a
//! Latin encoding is strong.** Unhinted, it read nearly two files in a hundred of a sample of the
//! local corpus, Portuguese and French ones, as Central European, Turkish or Baltic (`vocę`,
//! `năo`), took Spanish `¡¡¡` and `©` for GBK, and read Korean files that hold a syllable to an
//! event as Cyrillic. So a guess stands where its text is mostly letters or marks of another script
//! ([`reads_as_another_script`]), Vietnamese in Windows-1258 among them; where the file's language
//! expects it ([`LATIN_DOMAINS`]); or where a Central European, Turkish or Baltic language's letters
//! read the file and Windows-1252's do not ([`latin_family`]). A file that decodes cleanly to
//! Hangul or kana is that ([`korean_or_japanese`]).

use encoding_rs::{
    EUC_KR, Encoding, ISO_8859_2, ISO_8859_4, ISO_8859_13, SHIFT_JIS, UTF_8, WINDOWS_1250,
    WINDOWS_1252, WINDOWS_1254, WINDOWS_1257, WINDOWS_1258,
};
use serde::Serialize;

/// How the encoding for a file was arrived at.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum EncodingSource {
    /// Taken from the package manifest's `lyric_encoding` field, which always wins.
    Declared,
    /// The bytes are valid UTF-8.
    Utf8,
    /// Statistically detected from the file's own lyric bytes.
    Detected,
    /// Nothing else applied; CP1252 as the historical lowest common denominator.
    Fallback,
}

/// Whether an encoding label names something that can actually be decoded with.
///
/// **This exists so packaging can refuse what playback has to tolerate**, and the asymmetry is
/// deliberate. [`TextDecoder::resolve`] falls through to ordinary detection when a declared label is
/// unrecognised — it must, because refusing to play a song over a manifest typo would be the worse
/// failure, and there is a test pinning it. But that leniency also meant a packager who wrote
/// `cp-1252` or `Shift-JIS-2004` got detection's guess, silently: no problem reported by
/// `km-pack check`, no warning in the builder, nothing in the log. The symptom was mojibake on
/// exactly the songs the field had been set to fix.
///
/// The whole label vocabulary is the WHATWG Encoding Standard's, which is what `encoding_rs`
/// implements — so `windows-1252`, `cp1252` and `Windows-1252` are all the same known label, and
/// `cp-1252` is not a label at all.
#[must_use]
pub fn is_known_label(label: &str) -> bool {
    Encoding::for_label(label.as_bytes()).is_some()
}

/// A top-level domain, as `chardetng` takes it for a hint, whose language writes a Latin-script
/// 8-bit encoding other than Windows-1252, and the encodings a guess so hinted may be.
///
/// **This is how a file's language lets a Latin guess stand that [`reads_as_another_script`]
/// refuses.** On a short file a few accented letters read as well in windows-1250 as in
/// windows-1252, and the domain says which. A Polish file hinted to `pl` that still comes out
/// windows-1257 is not taken.
const LATIN_DOMAINS: &[(&[u8], &[&Encoding])] = &[
    (b"pl", CENTRAL),
    (b"cz", CENTRAL),
    (b"sk", CENTRAL),
    (b"hu", CENTRAL),
    (b"hr", CENTRAL),
    (b"si", CENTRAL),
    (b"ba", CENTRAL),
    (b"ro", CENTRAL),
    (b"tr", TURKISH),
    (b"lt", BALTIC),
    (b"lv", BALTIC),
    (b"ee", BALTIC),
];

/// Central European: Windows-1250 and ISO-8859-2.
const CENTRAL: &[&Encoding] = &[WINDOWS_1250, ISO_8859_2];
/// Turkish: Windows-1254 (ISO-8859-9 is the same letters, and `encoding_rs` reads it as 1254).
const TURKISH: &[&Encoding] = &[WINDOWS_1254];
/// Baltic: Windows-1257, ISO-8859-13 and ISO-8859-4.
const BALTIC: &[&Encoding] = &[WINDOWS_1257, ISO_8859_13, ISO_8859_4];

/// The Latin encodings a guess hinted with `domain` may be, or `None` for a domain whose legacy
/// files are Windows-1252.
fn latin_domain(domain: &[u8]) -> Option<&'static [&'static Encoding]> {
    LATIN_DOMAINS
        .iter()
        .find(|(tld, _)| tld.eq_ignore_ascii_case(domain))
        .map(|&(_, encodings)| encodings)
}

/// The letters past ASCII that Western European languages write, and that Windows-1252 has:
/// French, Spanish, Portuguese, Italian, Catalan, German, Dutch, Danish, Norwegian, Swedish,
/// Finnish. Not `þ`, `ð` or `ý`, which only Icelandic and Faroese write, nor `š`, `ž` or `Ÿ`,
/// which are in the encoding for the odd loanword: in a file, they are where Windows-1252 reads
/// the bytes of another encoding's letters (Turkish `ş`, `ı`, `ğ`; Czech `š`, `ž`; Polish `ź`).
const WESTERN_LETTERS: &str = "áàâãäåæçéèêëíìîïñóòôõöøúùûüÿßœÁÀÂÃÄÅÆÇÉÈÊËÍÌÎÏÑÓÒÔÕÖØÚÙÛÜŒ";

/// The letters past ASCII of each language [`latin_family`] recognizes, with the encoding its
/// legacy files are in.
///
/// **One language at a time, not a family's letters together**, because what reads wrongly in a
/// family's encoding reads as letters of several of its languages at once: Portuguese in
/// Windows-1250 is Romanian `ă`, Hungarian `ő`, Polish `ę` and Slovak `ŕ`; Russian in Windows-1251
/// read as Windows-1250 is `Îđęĺńňđ`, Romanian, Croatian, Polish and Slovak; Turkish is `ţ`, `ý`,
/// `đ`. No song is written in four languages a letter at a time.
///
/// Hungarian is here but is not found: its `ő` and `ű` are Windows-1252's `õ` and `û`, which
/// Portuguese and French write, so Windows-1252 reads it as plausibly. Estonian rarely is, since
/// its letters but `š` and `ž` are Windows-1252's too.
const LATIN_LETTERS: &[(&Encoding, &str)] = &[
    // Lithuanian, Latvian, Estonian.
    (WINDOWS_1257, "ąčęėįšųūžĄČĘĖĮŠŲŪŽ"),
    (WINDOWS_1257, "āčēģīķļņšūžĀČĒĢĪĶĻŅŠŪŽ"),
    (WINDOWS_1257, "äöõüšžÄÖÕÜŠŽ"),
    // Turkish.
    (WINDOWS_1254, "çğıöşüâîûÇĞİÖŞÜÂÎÛ"),
    // Polish, Czech, Slovak, Hungarian, Croatian with Slovene and Bosnian, Romanian (with the
    // cedilla, as Windows-1250 has it).
    (WINDOWS_1250, "ąćęłńóśźżĄĆĘŁŃÓŚŹŻ"),
    (WINDOWS_1250, "áčďéěíňóřšťúůýžÁČĎÉĚÍŇÓŘŠŤÚŮÝŽ"),
    (WINDOWS_1250, "áäčďéíĺľňóôŕšťúýžÁÄČĎÉÍĹĽŇÓÔŔŠŤÚÝŽ"),
    (WINDOWS_1250, "áéíóöőúüűÁÉÍÓÖŐÚÜŰ"),
    (WINDOWS_1250, "čćđšžČĆĐŠŽ"),
    (WINDOWS_1250, "ăâîşţĂÂÎŞŢ"),
];

/// Characters that sit between letters in any language's text, so are no evidence against a
/// reading there: apostrophes, the soft hyphen, dashes and the middle dot.
const NEUTRAL: &str = "’‘´`\u{AD}–—·";

/// The ordinal indicators, which Unicode counts as letters but [`reading`] does not: Portuguese
/// and Spanish write `nº` and `1ª`, never `aºa`, which is Romanian `aşa` in Windows-1252.
const ORDINALS: &str = "ªº";

/// How one encoding reads a file's text past ASCII, for [`latin_family`].
#[derive(Debug, Clone, Copy)]
struct Reading {
    /// Letters that its languages write.
    letters: usize,
    /// Evidence that it reads the file wrongly: a letter its languages do not write, or a capital
    /// after a small letter, or [`BETWEEN_LETTERS`] for a character that is not a letter between
    /// two that are.
    errors: usize,
}

/// What a character that is not a letter, between two that are, counts against a reading: in
/// `pi³ka` or `mo¿e` it stands where the word has a letter, which a stray letter does not say as
/// surely.
const BETWEEN_LETTERS: usize = 2;

/// How `encoding` reads `bytes`, against `letters`, those its languages write.
///
/// A character past ASCII written twice or more in a row is skipped: a run of them is an ornament
/// around a title (`ªªªHeresyªªª`, which Windows-1250 reads as `ŞŞŞHeresyŞŞŞ`), which says nothing
/// about the words, and the long vowels of Finnish and Estonian (`pää`, `rõõm`) are only a little
/// evidence lost. A capital right after a small letter, or a small letter right before a capital,
/// is an error, even one the language writes: Vietnamese in the VNI font encoding writes a tone as
/// a letter after the vowel, which Windows-1250 reads as `ngaĚy`, and binary noise in a text event
/// reads as `źCźAź`, never so in words.
fn reading(encoding: &'static Encoding, bytes: &[u8], letters: &str) -> Reading {
    let (text, _, _) = encoding.decode(bytes);
    let chars: Vec<char> = text.chars().collect();
    let is_letter = |c: char| c.is_alphabetic() && !ORDINALS.contains(c);
    let mut read = Reading {
        letters: 0,
        errors: 0,
    };
    for (i, &ch) in chars.iter().enumerate() {
        let before = i.checked_sub(1).map(|j| chars[j]);
        let after = chars.get(i + 1).copied();
        if ch.is_ascii() || before == Some(ch) || after == Some(ch) {
            continue;
        }
        if is_letter(ch) {
            let lower_before = before.is_some_and(|c| is_letter(c) && c.is_lowercase());
            let upper_after = after.is_some_and(|c| is_letter(c) && c.is_uppercase());
            let misplaced =
                (ch.is_uppercase() && lower_before) || (ch.is_lowercase() && upper_after);
            if letters.contains(ch) && !misplaced {
                read.letters += 1;
            } else {
                read.errors += 1;
            }
        } else if !NEUTRAL.contains(ch)
            && before.is_some_and(is_letter)
            && after.is_some_and(is_letter)
        {
            read.errors += BETWEEN_LETTERS;
        }
    }
    read
}

/// The Central European, Turkish or Baltic encoding a file that names no language is written in,
/// where the evidence says Windows-1252 reads it wrongly and that encoding reads it right.
///
/// **This asks for evidence `chardetng` does not.** Unhinted, `chardetng` reads Portuguese as
/// windows-1250, because the bytes of `ã`, `õ` and `ê` are Romanian `ă`, Hungarian `ő` and Polish
/// `ę` there: every byte is a plausible letter in both. So each encoding is asked whether one of
/// its languages ([`LATIN_LETTERS`]) writes the letters it reads, over the whole file
/// ([`Reading`]): Windows-1252 reads Polish `ł` as `³`, `ż` as `¿`, Czech `š` as `š` and Turkish
/// `ş` as `þ`, which no Western language writes in those places. A candidate is taken only when it
/// reads [`MIN_SCRIPT_LETTERS`] letters, at most one error in [`FAMILY_ERRORS`], and Windows-1252
/// errs more by [`FAMILY_MARGIN`]: a Portuguese file reads clean in Windows-1252, so no candidate
/// can beat it, however plausible its letters look. With each family's letters taken together
/// instead of one language's, it took Vietnamese, Russian and noisy files for Central European.
///
/// Each language is read in its Windows encoding, and in `guess` too where that is ISO-8859-2, -13
/// or -4 and the language's family: those differ from the Windows ones in where some letters are.
/// The reading with the fewest errors is the best, and of two with as few, the first in
/// [`LATIN_LETTERS`]: a Latvian line without `ļ`, `ņ` or `ķ` reads clean as Turkish too (`ē` as
/// `ç`, `ž` as `ş`), while Turkish reads its `ı` as `ż` in Windows-1257.
fn latin_family(guess: &'static Encoding, bytes: &[u8]) -> Option<&'static Encoding> {
    let western = reading(WINDOWS_1252, bytes, WESTERN_LETTERS);
    if western.errors == 0 {
        return None;
    }
    let iso = |family: &Encoding| {
        let central = guess == ISO_8859_2 && family == WINDOWS_1250;
        let baltic = (guess == ISO_8859_13 || guess == ISO_8859_4) && family == WINDOWS_1257;
        (central || baltic).then_some(guess)
    };
    let (encoding, best) = LATIN_LETTERS
        .iter()
        .flat_map(|&(family, letters)| {
            std::iter::once(family)
                .chain(iso(family))
                .map(move |encoding| (encoding, reading(encoding, bytes, letters)))
        })
        .min_by_key(|(_, read)| (read.errors, usize::MAX - read.letters))?;
    let taken = best.letters >= MIN_SCRIPT_LETTERS
        && best.errors * FAMILY_ERRORS <= best.letters
        && western.errors >= best.errors + FAMILY_MARGIN.max(best.letters / FAMILY_MARGIN_SHARE);
    taken.then_some(encoding)
}

/// [`latin_family`] takes a candidate with at most one error to this many letters it reads.
const FAMILY_ERRORS: usize = 20;
/// The fewest more errors than a candidate's that Windows-1252 must make, in [`latin_family`]...
const FAMILY_MARGIN: usize = 4;
/// ...or, on a longer file, one in this many of the letters the candidate reads.
const FAMILY_MARGIN_SHARE: usize = 10;

/// Whether `guess` decodes `bytes` into the letters of a script other than Latin.
///
/// A guess stands only where its text is mostly letters, and mostly letters outside the Latin
/// blocks: Cyrillic, Greek, Hebrew, Arabic, Thai, Japanese, Chinese, Korean. A Latin-script 8-bit
/// encoding other than Windows-1252 is taken only for a file whose language says it
/// ([`LATIN_DOMAINS`]) or on the evidence of the letters themselves ([`latin_family`]); otherwise a
/// package declares it.
fn reads_as_another_script(guess: &'static Encoding, bytes: &[u8]) -> bool {
    if guess == WINDOWS_1252 {
        return false;
    }
    if guess == WINDOWS_1258 {
        return reads_as_vietnamese(bytes);
    }
    let multi_byte = !guess.is_single_byte();
    let text = if multi_byte {
        // A double-byte guess that leaves a malformed pair is not the file's encoding.
        match guess.decode_without_bom_handling_and_without_replacement(bytes) {
            Some(text) => text,
            None => return false,
        }
    } else {
        guess.decode(bytes).0
    };
    let (mut letters, mut latin, mut other, mut cjk_marks) = (0usize, 0usize, 0usize, 0usize);
    let mut before: Option<char> = None;
    for ch in text.chars().filter(|c| !c.is_ascii()) {
        // A run of one character is an ornament (`ÆÆÆ` is Cyrillic `ЦЦЦ` in ISO-8859-5), no
        // evidence of a script, as in [`reading`].
        let repeated = !multi_byte && before == Some(ch);
        before = Some(ch);
        if repeated {
            continue;
        }
        if ch.is_alphabetic() {
            letters += 1;
            // Latin-1, Latin Extended-A and -B, IPA, and Latin Extended Additional.
            if u32::from(ch) < 0x370 || (0x1E00..0x1F00).contains(&u32::from(ch)) {
                latin += 1;
            }
        } else if multi_byte && is_cjk_mark(ch) {
            cjk_marks += 1;
        } else {
            other += 1;
        }
    }
    if multi_byte {
        // A double-byte guess has been through `chardetng`'s check of every pair, and a title in
        // `「」` with an ideographic space has no letter past ASCII at all; what refuses Spanish
        // `¡¡¡` and `©` read as pairs is that they decode to symbols, not to letters or CJK marks.
        let script = letters - latin + cjk_marks;
        return script > other && latin <= letters - latin;
    }
    // A single-byte one matches anything, so it needs more letters to stand on.
    letters - latin >= MIN_SCRIPT_LETTERS && letters > other && latin * 2 < letters
}

/// CJK punctuation and full-width forms: the ideographic space, `「」`, `『』`, `～`. Only a
/// double-byte encoding of Chinese, Japanese or Korean puts them in a file.
fn is_cjk_mark(ch: char) -> bool {
    matches!(u32::from(ch), 0x3000..=0x303F | 0xFF00..=0xFFEF)
}

/// Whether `bytes` read as Vietnamese in Windows-1258: [`MIN_SCRIPT_LETTERS`] of `đ`, `ơ`, `ư` and
/// the tone marks Windows-1258 writes as combining characters after a vowel, at least one of them a
/// tone mark.
///
/// Vietnamese is Latin script, so [`reads_as_another_script`]'s count calls it Latin; but no other
/// language writes these, and a file `chardetng` takes for Windows-1258 is Vietnamese. Windows-1252
/// reads `CỐ` as `CÔì` and `ư` as `ý`.
fn reads_as_vietnamese(bytes: &[u8]) -> bool {
    let (text, _, _) = WINDOWS_1258.decode(bytes);
    let (mut marks, mut tones) = (0usize, 0usize);
    let mut before: Option<char> = None;
    for ch in text.chars() {
        if matches!(ch, 'đ' | 'Đ' | 'ơ' | 'Ơ' | 'ư' | 'Ư') {
            marks += 1;
        } else if matches!(
            ch,
            '\u{300}' | '\u{301}' | '\u{303}' | '\u{309}' | '\u{323}'
        ) && before.is_some_and(char::is_alphabetic)
        {
            marks += 1;
            tones += 1;
        }
        before = Some(ch);
    }
    marks >= MIN_SCRIPT_LETTERS && tones > 0
}

/// Whether the bytes past ASCII are pairs from KS X 1001, EUC-KR proper (both bytes `0xA1` or
/// above), all but one in [`EUC_KR_TOLERANCE`].
///
/// `encoding_rs`'s EUC-KR is Windows-949, which also pairs a high byte with an ASCII letter, so
/// `´s` and `’t` in an English file written in Windows-1252 decode as Hangul. Korean karaoke files
/// are EUC-KR proper, give or take a stray byte in a track name.
fn mostly_strict_euc_kr(bytes: &[u8]) -> bool {
    let (mut pairs, mut broken) = (0usize, 0usize);
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] < 0x80 {
            i += 1;
            continue;
        }
        match bytes.get(i + 1) {
            Some(&trail) if bytes[i] >= 0xA1 && trail >= 0xA1 => {
                pairs += 1;
                i += 2;
            }
            _ => {
                broken += 1;
                i += 1;
            }
        }
    }
    pairs > 0 && broken * EUC_KR_TOLERANCE <= pairs
}

/// One broken pair in this many is let pass by [`mostly_strict_euc_kr`].
const EUC_KR_TOLERANCE: usize = 50;

/// The fewest letters of another script that a single-byte guess in [`reads_as_another_script`],
/// and [`korean_or_japanese`], take as evidence: one `°` read as a Cyrillic `А` is not a Russian
/// song.
const MIN_SCRIPT_LETTERS: usize = 8;

/// The double-byte encoding `bytes` are written in, where they read as Korean or Japanese without
/// a single malformed sequence.
///
/// **`chardetng` misses Korean karaoke files.** Their lyric events hold one syllable each, two
/// bytes and a space, and it reads them as ISO-8859-5 or windows-1251: Korean drawn as Cyrillic
/// nonsense. Text in an 8-bit encoding almost never
/// decodes as EUC-KR or Shift-JIS without an error, since a lone accented letter beside a space is
/// a broken pair, so a whole file that does (for EUC-KR, but for a stray byte), and decodes mostly
/// to Hangul or kana, is that.
///
/// A few letters are not enough: Spanish `¡¡¡B` is a valid pair and a Hangul syllable in the
/// Windows-949 extension of EUC-KR, so a file needs [`MIN_SCRIPT_LETTERS`] of them, and more
/// letters than other characters.
fn korean_or_japanese(bytes: &[u8]) -> Option<&'static Encoding> {
    let candidates: [(&'static Encoding, std::ops::RangeInclusive<u32>); 2] = [
        (EUC_KR, 0xAC00..=0xD7AF),    // Hangul syllables
        (SHIFT_JIS, 0x3040..=0x30FF), // Hiragana, Katakana
    ];
    for (encoding, script) in candidates {
        let text = if encoding == EUC_KR {
            if !mostly_strict_euc_kr(bytes) {
                continue;
            }
            encoding.decode_without_bom_handling(bytes).0
        } else {
            let Some(text) = encoding.decode_without_bom_handling_and_without_replacement(bytes)
            else {
                continue;
            };
            text
        };
        let (mut letters, mut in_script, mut other) = (0usize, 0usize, 0usize);
        let mut before: Option<char> = None;
        for ch in text.chars().filter(|c| !c.is_ascii()) {
            // A run of one character is an ornament, not words: a rule of `ÆÆÆ` in Windows-1252
            // is a valid EUC-KR syllable over and over.
            let repeated = before == Some(ch);
            before = Some(ch);
            if repeated {
                continue;
            }
            if ch.is_alphabetic() {
                letters += 1;
                in_script += usize::from(script.contains(&u32::from(ch)));
            } else {
                other += 1;
            }
        }
        if in_script >= MIN_SCRIPT_LETTERS && letters > other && in_script * 2 > letters {
            return Some(encoding);
        }
    }
    None
}

/// A decided encoding, applied to every text event in one file.
#[derive(Debug, Clone, Copy)]
pub struct TextDecoder {
    encoding: &'static Encoding,
    source: EncodingSource,
}

impl TextDecoder {
    /// Resolves the encoding for a file.
    ///
    /// `samples` should be every lyric or text payload in the file — the more bytes, the better
    /// detection behaves. `declared` is an encoding label (as in `Shift_JIS`, `windows-1252`,
    /// `windows-949`) from the package manifest, and takes precedence when it names a known encoding.
    ///
    /// **The label vocabulary is the WHATWG Encoding Standard's, not the platform's codepage names**,
    /// and the difference bites: `cp1252` is a label and `cp-1252` is not, `windows-949` and
    /// `euc-kr` are labels and `cp949` -- the spelling this very line used to give as an example --
    /// is not one at all. An unrecognised label falls through to detection here, deliberately; it is
    /// `Manifest::problems` that refuses to let one ship, and `encoding::is_known_label` is the test
    /// both of them use.
    pub fn resolve(samples: &[&[u8]], declared: Option<&str>) -> Self {
        Self::resolve_for_domain(samples, declared, None)
    }

    /// [`Self::resolve`], told which country's text the bytes most likely are.
    ///
    /// `domain` is a top-level domain such as `pt`, which is the hint `chardetng` takes. **A short
    /// file is where it matters**: a few accented letters in otherwise ASCII words read as well in
    /// windows-1250 as in windows-1252, and Portuguese `ê` becomes Polish `ę`. A file that names its
    /// language says which of the two it is.
    pub fn resolve_for_domain(
        samples: &[&[u8]],
        declared: Option<&str>,
        domain: Option<&[u8]>,
    ) -> Self {
        if let Some(label) = declared
            && let Some(encoding) = Encoding::for_label(label.as_bytes())
        {
            return Self {
                encoding,
                source: EncodingSource::Declared,
            };
        }

        let total: usize = samples.iter().map(|s| s.len()).sum();
        if total == 0 {
            return Self {
                encoding: UTF_8,
                source: EncodingSource::Utf8,
            };
        }

        let mut joined = Vec::with_capacity(total);
        for sample in samples {
            joined.extend_from_slice(sample);
        }

        // Pure ASCII is valid in every encoding we would consider, so calling it UTF-8 is both
        // correct and stable -- detection on ASCII-only input is a coin flip worth avoiding.
        if std::str::from_utf8(&joined).is_ok() {
            return Self {
                encoding: UTF_8,
                source: EncodingSource::Utf8,
            };
        }

        // ISO-2022-JP is allowed: these are local files, not web content that could run scripts,
        // and it is a real encoding for Japanese karaoke files. UTF-8 is denied because the check
        // above already ruled it out, so letting the detector guess it would only produce mojibake.
        let mut detector = chardetng::EncodingDetector::new(chardetng::Iso2022JpDetection::Allow);
        detector.feed(&joined, true);
        let guess = detector.guess(domain, chardetng::Utf8Detection::Deny);
        // See the module docs: a Latin guess stands only where the language expects it.
        let expected = domain
            .and_then(latin_domain)
            .is_some_and(|encodings| encodings.contains(&guess));
        let mut encoding = if expected || reads_as_another_script(guess, &joined) {
            guess
        } else if domain.is_none()
            // A line between events, so that the end of one is not read beside the start of the
            // next: `Words` then `Ştiu` is not `WordsŞtiu`.
            && let Some(latin) = latin_family(guess, &samples.join(&b'\n'))
        {
            latin
        } else {
            WINDOWS_1252
        };
        if encoding.is_single_byte()
            && let Some(cjk) = korean_or_japanese(&joined)
        {
            encoding = cjk;
        }
        // chardetng falls back to windows-1252 itself; distinguish that from a positive guess so
        // the tooling can report how much to trust the text.
        let source = if encoding == WINDOWS_1252 {
            EncodingSource::Fallback
        } else {
            EncodingSource::Detected
        };
        Self { encoding, source }
    }

    /// A decoder that trusts the bytes to be UTF-8, for tests and synthetic input.
    pub fn utf8() -> Self {
        Self {
            encoding: UTF_8,
            source: EncodingSource::Utf8,
        }
    }

    /// The encoding's canonical name, suitable for storing in a package manifest.
    pub fn name(&self) -> &'static str {
        self.encoding.name()
    }

    /// How this encoding was chosen.
    pub fn source(&self) -> EncodingSource {
        self.source
    }

    /// Decodes one payload, replacing malformed sequences rather than failing.
    ///
    /// A lyric that renders imperfectly is far better than a song that refuses to load.
    pub fn decode(&self, bytes: &[u8]) -> String {
        let (text, _, _) = self.encoding.decode(bytes);
        text.into_owned()
    }
}

/// A UTF-16 file, re-encoded as UTF-8, where its byte-order mark says it is one.
///
/// Windows editors save text files this way, and no byte scanner here reads UTF-16.
pub(crate) fn from_utf16(bytes: &[u8]) -> Option<Vec<u8>> {
    let encoding = match bytes {
        [0xFF, 0xFE, ..] => encoding_rs::UTF_16LE,
        [0xFE, 0xFF, ..] => encoding_rs::UTF_16BE,
        _ => return None,
    };
    let (text, _) = encoding.decode_with_bom_removal(bytes);
    Some(text.into_owned().into_bytes())
}

/// Reads a whole text file as words, whatever a text editor saved it in.
///
/// A byte-order mark decides first, for UTF-16 and for UTF-8. Without one the whole file decides
/// once, as a MIDI file's lyrics do. Every line ends in a line feed, so a reader of the text meets
/// one kind of line ending.
#[must_use]
pub fn decode_text_file(bytes: &[u8]) -> String {
    let transcoded = from_utf16(bytes);
    let bytes = transcoded.as_deref().unwrap_or(bytes);
    let bytes = bytes.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(bytes);
    let text = TextDecoder::resolve(&[bytes], None).decode(bytes);
    text.replace("\r\n", "\n").replace('\r', "\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_text_file_reads_the_same_in_every_encoding_an_editor_saves() {
        let words = "Olá, coração\nsegunda linha\n";
        let mut utf8_bom = b"\xEF\xBB\xBF".to_vec();
        utf8_bom.extend_from_slice(words.as_bytes());
        let mut utf16: Vec<u8> = vec![0xFF, 0xFE];
        utf16.extend(words.encode_utf16().flat_map(u16::to_le_bytes));
        let (legacy, _, _) = WINDOWS_1252.encode(words);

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
    fn ascii_is_treated_as_utf8_without_detection() {
        let decoder = TextDecoder::resolve(&[b"Hello ", b"world"], None);
        assert_eq!(decoder.source(), EncodingSource::Utf8);
        assert_eq!(decoder.decode(b"Hello"), "Hello");
    }

    #[test]
    fn valid_utf8_is_preferred_over_detection() {
        let text = "Sei que vou te amar por toda a minha vida".as_bytes();
        let decoder = TextDecoder::resolve(&[text], None);
        assert_eq!(decoder.source(), EncodingSource::Utf8);
        assert_eq!(
            decoder.decode(text),
            "Sei que vou te amar por toda a minha vida"
        );
    }

    #[test]
    fn a_declared_encoding_wins_even_when_the_bytes_look_like_something_else() {
        // Valid UTF-8 bytes, but the manifest says CP1252, so they decode as CP1252 would.
        let bytes = "cção".as_bytes();
        let decoder = TextDecoder::resolve(&[bytes], Some("windows-1252"));
        assert_eq!(decoder.source(), EncodingSource::Declared);
        assert_eq!(decoder.name(), "windows-1252");
        assert_ne!(decoder.decode(bytes), "cção");
    }

    #[test]
    fn an_unknown_declared_label_falls_through_to_the_normal_order() {
        let decoder = TextDecoder::resolve(&[b"plain"], Some("not-an-encoding"));
        assert_eq!(decoder.source(), EncodingSource::Utf8);
    }

    /// The label vocabulary is the standard's, and the near misses are the point.
    ///
    /// `is_known_label` is what lets `Manifest::problems` refuse a label the test above deliberately
    /// tolerates. The pairs below are what a person actually types: a platform codepage name, or a
    /// hyphen where the standard has none. **`cp949` is in here because this crate's own doc used to
    /// offer it as an example of a valid label**, and it is not one.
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
    fn malformed_bytes_are_replaced_rather_than_failing() {
        let decoder = TextDecoder::utf8();
        let decoded = decoder.decode(&[b'a', 0xFF, b'b']);
        assert!(decoded.starts_with('a') && decoded.ends_with('b'));
    }

    #[test]
    fn empty_input_does_not_panic() {
        let decoder = TextDecoder::resolve(&[], None);
        assert_eq!(decoder.decode(b""), "");
    }

    // --- the detection branch --------------------------------------------------------------------
    //
    // Everything above this line stops before `chardetng` is reached: a declared label, empty input
    // and valid UTF-8 all return earlier, and CP1252 is what the detector answers when it has
    // nothing. So these are the only tests here that exercise a *positive* guess, which is the
    // decision the manifest's `lyric_encoding` override exists to correct.
    //
    // The bytes are written out rather than produced by encoding them, so what is being tested is
    // the decision and not a round trip through `encoding_rs` and back. Each was taken from the
    // encoder once and the decoded string is asserted, so a wrong byte fails rather than passing
    // quietly.

    /// `これは にほんご の もじ を よむ ため の みじかい ぶんしょう です`, in Shift-JIS.
    ///
    /// Split the way a file's lyric events are, because that is how [`TextDecoder::resolve`] is fed.
    const JAPANESE_SHIFT_JIS: [&[u8]; 3] = [
        &[0x82, 0xb1, 0x82, 0xea, 0x82, 0xcd, 0x20],
        &[
            0x82, 0xc9, 0x82, 0xd9, 0x82, 0xf1, 0x82, 0xb2, 0x20, 0x82, 0xcc, 0x20, 0x82, 0xe0,
            0x82, 0xb6, 0x20, 0x82, 0xf0, 0x20, 0x82, 0xe6, 0x82, 0xde, 0x20,
        ],
        &[
            0x82, 0xbd, 0x82, 0xdf, 0x20, 0x82, 0xcc, 0x20, 0x82, 0xdd, 0x82, 0xb6, 0x82, 0xa9,
            0x82, 0xa2, 0x20, 0x82, 0xd4, 0x82, 0xf1, 0x82, 0xb5, 0x82, 0xe5, 0x82, 0xa4, 0x20,
            0x82, 0xc5, 0x82, 0xb7,
        ],
    ];

    /// `příliš žluťoučký kůň úpěl ďábelské ódy`, in CP1250.
    ///
    /// The Czech pangram, which is here for the property a pangram has: it carries every diacritic
    /// the code page adds, so the sample is Central European by more than one byte.
    const CZECH_CP1250: [&[u8]; 3] = [
        &[0x70, 0xf8, 0xed, 0x6c, 0x69, 0x9a, 0x20],
        &[
            0x9e, 0x6c, 0x75, 0x9d, 0x6f, 0x75, 0xe8, 0x6b, 0xfd, 0x20, 0x6b, 0xf9, 0xf2, 0x20,
        ],
        &[
            0xfa, 0x70, 0xec, 0x6c, 0x20, 0xef, 0xe1, 0x62, 0x65, 0x6c, 0x73, 0x6b, 0xe9, 0x20,
            0xf3, 0x64, 0x79,
        ],
    ];

    fn decode_all(decoder: &TextDecoder, samples: &[&[u8]]) -> String {
        samples.iter().map(|s| decoder.decode(s)).collect()
    }

    #[test]
    fn japanese_lyrics_are_detected_as_shift_jis() {
        let decoder = TextDecoder::resolve(&JAPANESE_SHIFT_JIS, None);
        assert_eq!(decoder.name(), "Shift_JIS");
        assert_eq!(
            decoder.source(),
            EncodingSource::Detected,
            "a positive guess, not the CP1252 fallback"
        );
        assert_eq!(
            decode_all(&decoder, &JAPANESE_SHIFT_JIS),
            "これは にほんご の もじ を よむ ため の みじかい ぶんしょう です"
        );
    }

    #[test]
    fn central_european_lyrics_are_detected_as_windows_1250() {
        // The bytes are legal CP1252 as well -- they would read as `pøíli` and `žluouèký` -- so
        // nothing structural forces this answer and the statistics have to carry it. That is why
        // the sample is a pangram rather than one accented word.
        let decoder = TextDecoder::resolve(&CZECH_CP1250, None);
        assert_eq!(decoder.name(), "windows-1250");
        assert_eq!(decoder.source(), EncodingSource::Detected);
        assert_eq!(
            decode_all(&decoder, &CZECH_CP1250),
            "příliš žluťoučký kůň úpěl ďábelské ódy"
        );
    }

    #[test]
    fn ascii_track_names_do_not_dilute_the_decision() {
        // A real file hands detection every text-ish meta payload it holds, and most of them are
        // ASCII track names in English. They must not drown the lyrics that carry the evidence.
        let mut samples: Vec<&[u8]> = vec![b"Soft Karaoke", b"Words", b"Melody", b"Bass", b"Drums"];
        samples.extend_from_slice(&JAPANESE_SHIFT_JIS);
        let decoder = TextDecoder::resolve(&samples, None);
        assert_eq!(decoder.name(), "Shift_JIS");
        assert_eq!(decoder.source(), EncodingSource::Detected);
    }

    #[test]
    fn a_declared_label_beats_a_positive_detection() {
        // Not only the fallback: a *confident* guess is overridden too, because the packager saying
        // so is the last word. This is the path that answers a file detection reads wrongly.
        let decoder = TextDecoder::resolve(&JAPANESE_SHIFT_JIS, Some("windows-1252"));
        assert_eq!(decoder.source(), EncodingSource::Declared);
        assert_eq!(decoder.name(), "windows-1252");
        assert_ne!(
            decode_all(&decoder, &JAPANESE_SHIFT_JIS),
            "これは にほんご の もじ を よむ ため の みじかい ぶんしょう です"
        );
    }

    /// `Ой, то не вечер, то не вечер`, in Windows-1251.
    const RUSSIAN_WINDOWS_1251: [&[u8]; 2] = [
        &[0xce, 0xe9, 0x2c, 0x20, 0xf2, 0xee, 0x20, 0xed, 0xe5, 0x20],
        &[
            0xe2, 0xe5, 0xf7, 0xe5, 0xf0, 0x2c, 0x20, 0xf2, 0xee, 0x20, 0xed, 0xe5, 0x20, 0xe2,
            0xe5, 0xf7, 0xe5, 0xf0,
        ],
    ];

    #[test]
    fn cyrillic_lyrics_are_detected_as_windows_1251() {
        let decoder = TextDecoder::resolve(&RUSSIAN_WINDOWS_1251, None);
        assert_eq!(decoder.name(), "windows-1251");
        assert_eq!(
            decode_all(&decoder, &RUSSIAN_WINDOWS_1251),
            "Ой, то не вечер, то не вечер"
        );
    }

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

    #[test]
    fn latin_1_lyrics_are_still_windows_1252() {
        let samples: [&[u8]; 2] = [b"cora\xE7\xE3o ", b"n\xE3o se engana"];
        assert_eq!(TextDecoder::resolve(&samples, None).name(), "windows-1252");
        // `você` and `não`, which `chardetng` reads as windows-1250 without a hint.
        let samples: [&[u8]; 3] = [b"Voc\xEA ", b"n\xE3o imagina ", b"a loucura de voc\xEA"];
        let decoder = TextDecoder::resolve(&samples, None);
        assert_eq!(decoder.name(), "windows-1252");
        assert_eq!(decoder.source(), EncodingSource::Fallback);
        // Spanish exclamations, which it can read as GBK punctuation.
        let samples: [&[u8]; 2] = [b"\xA1\xA1\xA1Boooomba!!! ", b"\xA1\xA1\xA1Seeexy!!!"];
        assert_eq!(TextDecoder::resolve(&samples, None).name(), "windows-1252");
        // Curly and acute apostrophes, which Windows-949 pairs with the letter after them.
        let samples: [&[u8]; 4] = [
            b"Let\x92s do it again, don\x92t stop ",
            b"I don\xB4t believe you\xB4re not the truth ",
            b"she\x92s the greatest, it\x92s yours, there\x92s no ",
            b"won\xB4t you, couldn\xB4t help, I\xB4d like, you\xB4ll ",
        ];
        assert_eq!(TextDecoder::resolve(&samples, None).name(), "windows-1252");
    }

    /// A sentence of each language in its legacy encoding, as a loose file with no language
    /// would have it: Central European ones in CP1250, Turkish in CP1254, Baltic ones in CP1257.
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

    /// A file that names no language is read in its Central European, Turkish or Baltic encoding
    /// where Windows-1252 reads its letters as no Western language writes them. Hungarian is the
    /// exception: its `ő` and `ű` are Windows-1252's `õ` and `û`, which Portuguese and French
    /// write, so it reads as plausibly in both and needs its language or a declared encoding.
    #[test]
    fn a_loose_latin_file_is_read_in_its_own_encoding() {
        for (language, bytes, encoding, text) in LATIN_FAMILIES {
            // ASCII track names beside the words, as a file has them.
            let samples: [&[u8]; 3] = [b"Words", bytes, b"Melody"];
            let decoder = TextDecoder::resolve(&samples, None);
            assert_eq!(decoder.name(), encoding, "{language}");
            if encoding != "windows-1252" {
                assert_eq!(decoder.decode(bytes), text, "{language}");
            }
        }
        let (_, hungarian, _, text) = LATIN_FAMILIES[8];
        let declared = TextDecoder::resolve(&[hungarian], Some("windows-1250"));
        assert_eq!(declared.decode(hungarian), text);
    }

    /// Western European sentences in Windows-1252, which no Latin family may take: in
    /// Windows-1250, Portuguese `ã`, `õ`, `ê` and `à` are `ă`, `ő`, `ę` and `ŕ`, and Danish `æ`,
    /// `ø` and `å` are `ć`, `ř` and `ĺ`, all letters Central European languages write.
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

    #[test]
    fn western_european_lyrics_stay_windows_1252() {
        for (language, bytes) in WESTERN {
            let samples: [&[u8]; 3] = [b"Words", bytes, b"Don\x92t stop, it\xb4s you"];
            assert_eq!(
                TextDecoder::resolve(&samples, None).name(),
                "windows-1252",
                "{language}"
            );
        }
        // An ornament around a title, `ŞŞŞ` in Windows-1250, is no evidence.
        let ornament = b"\xaa\xaa\xaa\xaa\xaa\xaaHeresy\xaa\xaa\xaa\xaa\xaa\xaa \xa91994";
        assert_eq!(reading(WINDOWS_1250, ornament, "ăâîşţĂÂÎŞŢ").letters, 0);
        assert!(latin_family(WINDOWS_1252, ornament).is_none());
    }

    /// Vietnamese in the VNI font encoding, a tone written as a letter after its vowel: every
    /// character is a Central European letter in Windows-1250 (`ngaĚy`, `SYŢ`), but a capital
    /// after a small letter is not where those languages write one.
    #[test]
    fn vietnamese_in_a_font_encoding_is_not_central_european() {
        let samples: [&[u8]; 2] = [
            b"SY\xde LU\xc2N \xde\xdd \xd0A\xde",
            b"M\xf4\xf2t nga\xccy anh nh\xf5\xec em, tr\xf4\xcci xanh m\xf4\xf2t nga\xccy, em nh\xf5\xec anh m\xe3i",
        ];
        let joined = samples.concat();
        assert!(latin_family(WINDOWS_1252, &joined).is_none());
        // Nor is Russian, where `chardetng` misses it: `Îé, ňî íĺ âĺ÷ĺđ` in Windows-1250, a
        // letter each of Romanian, Slovak and Croatian.
        assert!(latin_family(WINDOWS_1252, &RUSSIAN_WINDOWS_1251.concat()).is_none());
        // `chardetng` takes it for Windows-1258, which is Vietnamese's own: no encoding reads a
        // font encoding right, and that one at least keeps the file Vietnamese.
        assert_ne!(TextDecoder::resolve(&samples, None).name(), "windows-1250");
    }

    /// Vietnamese in Windows-1258 is Latin script, but `chardetng`'s guess for it stands:
    /// `NHẠC HOA: HỒ SỨ`, `PHƯƠNG UYÊN`, `BẠCH HẢI ĐƯỜNG`.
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
        // `chardetng` needs a whole file to guess it, so the guess is given here.
        assert!(reads_as_another_script(WINDOWS_1258, &samples.concat()));
        assert!(WINDOWS_1258.decode(samples[1]).0.contains("PHƯƠNG"));
        // Too few of its letters is not Vietnamese: `põe` is `pơe` in Windows-1258.
        assert!(!reads_as_vietnamese(b"p\xf5e"));
    }

    /// A Japanese title in Shift-JIS with no kana or kanji beyond its brackets and spaces, and a
    /// short one with a few, still reads as Japanese.
    #[test]
    fn a_short_japanese_title_stays_shift_jis() {
        // `「To Love You More」` and `『Xenogears』より「予感」`.
        let samples: [&[u8]; 2] = [
            b"\x81uTo Love You More\x81v",
            b"\x81wXenogears\x81x\x82\xe6\x82\xe8\x81u\x97\x5c\x8a\xb4\x81v",
        ];
        assert!(reads_as_another_script(SHIFT_JIS, &samples.concat()));
        // A copyright sign before a letter is a GBK pair too, a symbol rather than a letter.
        assert!(!reads_as_another_script(
            encoding_rs::GBK,
            b"Copyright\xa9MEL SIBAYAN"
        ));
    }

    /// A rule of one character over and over is an ornament: `ÆÆÆ` is Hangul `팎` in EUC-KR.
    #[test]
    fn an_ornament_is_not_korean() {
        let samples: [&[u8]; 2] = [&[0xc6; 44], b"\xa91995 All Rights Reserved"];
        assert_eq!(TextDecoder::resolve(&samples, None).name(), "windows-1252");
    }

    /// A few stray letters are not a language: one Czech word in an English song is not enough
    /// for [`latin_family`] to stand on.
    #[test]
    fn a_few_latin_letters_are_not_enough() {
        let samples: [&[u8]; 2] = [b"Dancing in the moonlight, ", b"Dvo\xf8\xe1k \x9e"];
        assert_eq!(TextDecoder::resolve(&samples, None).name(), "windows-1252");
    }

    /// Hinted by the file's language, each is read right, even a line too short to be read
    /// unhinted.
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
            // `ł` is the same byte in windows-1250 and ISO-8859-2, and `chardetng` names the
            // latter for that line: either is right.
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
        // And a domain does not stop another script being recognized.
        let russian = TextDecoder::resolve_for_domain(&RUSSIAN_WINDOWS_1251, None, Some(b"pl"));
        assert_eq!(russian.name(), "windows-1251");
    }
}
