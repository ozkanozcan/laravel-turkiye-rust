//! Turkish-aware text helpers: casing with the dotted and dotless `i`, ASCII folding, slugs and alphabetical order.
//!
//! Rust's own `to_uppercase` and `to_lowercase` follow the Unicode default rules, which turn `i` into `I` and `I` into
//! `i`. In Turkish `i` pairs with `İ` and `ı` pairs with `I`, so `"istanbul".to_uppercase()` is wrong for Turkish
//! text. The functions here apply the Turkish rules.
//!
//! ```
//! use laravel_turkiye::text::{ascii_slug, lower_tr, title_case_tr, upper_tr};
//!
//! assert_eq!(upper_tr("ışık istanbul"), "IŞIK İSTANBUL");
//! assert_eq!(lower_tr("IŞIK İSTANBUL"), "ışık istanbul");
//! assert_eq!(title_case_tr("ÇANKAYA MAHALLESİ"), "Çankaya Mahallesi");
//! assert_eq!(ascii_slug("Şanlıurfa"), "sanliurfa");
//! ```

use std::cmp::Ordering;

/// Uppercase a single character with the Turkish rules (`i` -> `İ`, `ı` -> `I`).
fn upper_char(c: char, out: &mut String) {
    match c {
        'i' => out.push('İ'),
        'ı' => out.push('I'),
        other => out.extend(other.to_uppercase()),
    }
}

/// Lowercase a single character with the Turkish rules (`İ` -> `i`, `I` -> `ı`).
fn lower_char(c: char, out: &mut String) {
    match c {
        'İ' => out.push('i'),
        'I' => out.push('ı'),
        other => out.extend(other.to_lowercase()),
    }
}

/// Uppercase with the Turkish rules: `i` becomes `İ` and `ı` becomes `I`.
#[must_use]
pub fn upper_tr(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    text.chars().for_each(|c| upper_char(c, &mut out));
    out
}

/// Lowercase with the Turkish rules: `İ` becomes `i` and `I` becomes `ı`.
#[must_use]
pub fn lower_tr(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    text.chars().for_each(|c| lower_char(c, &mut out));
    out
}

/// Whether a character separates words for [`title_case_tr`]. The apostrophe does not: `Kara'nın` keeps its suffix
/// in lowercase.
fn is_word_break(c: char) -> bool {
    c.is_whitespace() || matches!(c, '-' | '/' | '(' | ')' | '.' | ',' | ':' | ';' | '_')
}

/// Title case with the Turkish rules: the first letter of every word in uppercase, the rest in lowercase, so
/// `"ÇANKAYA MAHALLESİ"` becomes `"Çankaya Mahallesi"` and `"IŞIKLAR"` becomes `"Işıklar"`.
///
/// Words are split at whitespace, `-`, `/`, `.`, `,`, `(` and `)`; an apostrophe does not start a new word.
#[must_use]
pub fn title_case_tr(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut at_start = true;

    for c in text.chars() {
        if is_word_break(c) {
            out.push(c);
            at_start = true;
        } else if c.is_alphabetic() {
            if at_start {
                upper_char(c, &mut out);
            } else {
                lower_char(c, &mut out);
            }
            at_start = false;
        } else {
            out.push(c);
            // A digit or an apostrophe keeps the word going: `19 Mayıs`, `Kara'nın`.
            at_start = false;
        }
    }

    out
}

/// The ASCII replacement of a Turkish (or common accented) letter.
fn ascii_char(c: char) -> Option<char> {
    Some(match c {
        'ç' | 'Ç' => 'c',
        'ğ' | 'Ğ' => 'g',
        'ı' | 'İ' | 'î' | 'Î' => 'i',
        'ö' | 'Ö' => 'o',
        'ş' | 'Ş' => 's',
        'ü' | 'Ü' | 'û' | 'Û' => 'u',
        'â' | 'Â' => 'a',
        _ => return None,
    })
}

/// Lowercase with the Turkish rules and replace the Turkish letters with their ASCII look-alikes (`ş` -> `s`,
/// `ı` -> `i`, ...). Other characters are kept.
#[must_use]
pub fn ascii_fold(text: &str) -> String {
    let mut out = String::with_capacity(text.len());

    for c in lower_tr(text).chars() {
        out.push(ascii_char(c).unwrap_or(c));
    }

    out
}

/// A URL slug: ASCII, lowercase, words joined with `-`. `"Şanlıurfa"` becomes `"sanliurfa"`, `"19 Mayıs"` becomes
/// `"19-mayis"`.
#[must_use]
pub fn ascii_slug(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut pending_dash = false;

    for c in ascii_fold(text).chars() {
        if c.is_ascii_alphanumeric() {
            if pending_dash && !out.is_empty() {
                out.push('-');
            }
            pending_dash = false;
            out.push(c);
        } else {
            pending_dash = true;
        }
    }

    out
}

/// The key two names are compared by when they are looked up: lowercase, Turkish letters folded to ASCII, everything
/// that is not a letter or a digit removed. `"İSTANBUL"`, `"Istanbul"` and `"istanbul"` give the same key, and so do
/// `"Afyon Karahisar"` and `"Afyonkarahisar"`.
#[must_use]
pub fn search_key(text: &str) -> String {
    ascii_fold(text).chars().filter(char::is_ascii_alphanumeric).collect()
}

/// The position of a character in the Turkish alphabet; other characters sort after the letters, in code point order.
fn collation_rank(c: char) -> (u8, u32) {
    const ALPHABET: [char; 29] = [
        'a', 'b', 'c', 'ç', 'd', 'e', 'f', 'g', 'ğ', 'h', 'ı', 'i', 'j', 'k', 'l', 'm', 'n', 'o', 'ö', 'p', 'r', 's',
        'ş', 't', 'u', 'ü', 'v', 'y', 'z',
    ];

    let mut lower = String::new();
    lower_char(c, &mut lower);
    let c = lower.chars().next().unwrap_or(c);

    if c.is_ascii_digit() {
        return (0, u32::from(c));
    }

    match ALPHABET.iter().position(|letter| *letter == c) {
        Some(position) => (1, position as u32),
        None => (2, u32::from(c)),
    }
}

/// Compare two strings in Turkish alphabetical order (`c < ç`, `ı < i`, `s < ş`, `u < ü`). Digits sort before letters.
#[must_use]
pub fn cmp_tr(a: &str, b: &str) -> Ordering {
    a.chars().map(collation_rank).cmp(b.chars().map(collation_rank))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dotted_and_dotless_i() {
        assert_eq!(upper_tr("i"), "İ");
        assert_eq!(upper_tr("ı"), "I");
        assert_eq!(lower_tr("İ"), "i");
        assert_eq!(lower_tr("I"), "ı");
        assert_eq!(lower_tr("İSTANBUL"), "istanbul");
        assert_eq!(upper_tr("diyarbakır"), "DİYARBAKIR");
        assert_eq!(lower_tr("DİYARBAKIR"), "diyarbakır");
    }

    #[test]
    fn title_case_keeps_turkish_letters() {
        assert_eq!(title_case_tr("IĞDIR"), "Iğdır");
        assert_eq!(title_case_tr("İZMİR"), "İzmir");
        assert_eq!(title_case_tr("ŞİŞLİ"), "Şişli");
        assert_eq!(title_case_tr("ATATÜRK MAH."), "Atatürk Mah.");
        assert_eq!(title_case_tr("19 MAYIS MAHALLESİ"), "19 Mayıs Mahallesi");
        assert_eq!(title_case_tr("KARA'NIN KÖYÜ"), "Kara'nın Köyü");
        assert_eq!(title_case_tr("ADA-1/İÇ"), "Ada-1/İç");
    }

    #[test]
    fn slugs_are_ascii() {
        assert_eq!(ascii_slug("İstanbul"), "istanbul");
        assert_eq!(ascii_slug("Iğdır"), "igdir");
        assert_eq!(ascii_slug("Kırıkkale"), "kirikkale");
        assert_eq!(ascii_slug("  19 Mayıs / Merkez "), "19-mayis-merkez");
    }

    #[test]
    fn search_keys_ignore_case_accents_and_spaces() {
        let key = search_key("İSTANBUL");

        assert_eq!(key, "istanbul");
        assert_eq!(search_key("Istanbul"), key);
        assert_eq!(search_key("istanbul"), key);
        assert_eq!(search_key("Afyon Karahisar"), search_key("AFYONKARAHİSAR"));
        assert_eq!(search_key("ISPARTA"), "isparta");
    }

    #[test]
    fn turkish_alphabetical_order() {
        let mut names = vec![
            "Şişli",
            "Sarıyer",
            "Çatalca",
            "Cide",
            "Işık",
            "İnebolu",
            "Ilgaz",
            "Ümraniye",
            "Ulus",
        ];
        names.sort_by(|a, b| cmp_tr(a, b));

        assert_eq!(
            names,
            [
                "Cide",
                "Çatalca",
                "Ilgaz",
                "Işık",
                "İnebolu",
                "Sarıyer",
                "Şişli",
                "Ulus",
                "Ümraniye"
            ]
        );
    }
}
