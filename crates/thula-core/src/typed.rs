//! What is typed or pasted in a field, made safe to keep. Every language can be written:
//! only what cannot be seen is taken out, and what would never end is cut.

/// How long each thing can be, in characters.
pub const NAME: usize = 40;
pub const WORD: usize = 100;
/// Several words, or a key.
pub const LONG: usize = 500;

/// On one line, with single spaces. A space at the end stays: the next word is coming.
pub fn line(text: &str, longest: usize) -> String {
    let mut line = String::new();
    let mut length = 0;
    for c in text.chars() {
        let last = line.chars().next_back();
        let c = match c {
            _ if length == longest => break,
            // Tabs, ends of lines, and the spaces of other widths.
            c if c.is_whitespace() => ' ',
            c if c.is_control() || is_hidden(c) => continue,
            // Persian, Hindi and some emojis are written with these two.
            '\u{200C}' | '\u{200D}' if last.is_none_or(|c| c.is_ascii()) => continue,
            c => c,
        };
        if c == ' ' && last.is_none_or(|c| c == ' ') {
            continue;
        }
        line.push(c);
        length += 1;
    }
    line
}

/// They have no width, or change the direction of what follows.
fn is_hidden(c: char) -> bool {
    matches!(
        c,
        '\u{AD}' | '\u{180E}' | '\u{200B}' | '\u{200E}' | '\u{200F}' | '\u{FEFF}'
    ) || matches!(c, '\u{202A}'..='\u{202E}' | '\u{2060}'..='\u{206F}')
}

/// Whether there is something to read or to say in it.
pub fn says_something(text: &str) -> bool {
    text.chars().any(char::is_alphanumeric)
}

/// Whether two texts look the same.
pub fn same(one: &str, other: &str) -> bool {
    let plain = |text: &str| {
        let text = line(text, usize::MAX).to_lowercase();
        text.trim().replace(['\u{200C}', '\u{200D}'], "")
    };
    plain(one) == plain(other)
}

/// A key has no space, nor has an address or the name of a model: those come with the paste.
pub fn key(text: &str) -> String {
    let key = line(text, usize::MAX).replace(' ', "");
    key.chars().take(LONG).collect()
}

/// What cannot be in a key, by the rule of the web for them (RFC 6750).
pub fn not_in_a_key(key: &str) -> Option<char> {
    let allowed = |c: char| c.is_ascii_alphanumeric() || "-._~+/=".contains(c);
    key.chars().find(|c| !allowed(*c))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_cannot_be_seen_goes() {
        assert_eq!(line("  a\tb\r\n\u{A0} c ", WORD), "a b c ");
        assert_eq!(line("Gem\u{200B}ini\u{202E}\u{7}\u{FEFF}", NAME), "Gemini");
        assert_eq!(line("Gem\u{200D}ini", NAME), "Gemini");
        assert!(same(" ElevenLabs", "eleven\u{200B}labs "));
        assert!(!same("Eleven Labs", "ElevenLabs"));
    }

    #[test]
    fn every_language_and_sign_stays() {
        for text in [
            "Mot à mot (Gemini)",
            "--help",
            "Three.js",
            "qu’est-ce",
            "音声入力",
            "می\u{200C}خواهم",
            "👩\u{200D}💻 code",
        ] {
            assert_eq!(line(text, NAME), text);
            assert!(says_something(text));
        }
        assert!(!says_something("... -"));
    }

    #[test]
    fn what_never_ends_is_cut() {
        assert_eq!(line(&"é".repeat(5000), NAME).chars().count(), NAME);
        assert_eq!(key(&"k".repeat(5000)).len(), LONG);
    }

    #[test]
    fn a_key_is_only_plain_signs() {
        assert_eq!(key(" AIza-b_c\n .d "), "AIza-b_c.d");
        assert_eq!(not_in_a_key("AIza-b_c.d~+/="), None);
        assert_eq!(not_in_a_key("cl\u{e9}"), Some('é'));
        assert_eq!(not_in_a_key("\"AIza\""), Some('"'));
    }
}
