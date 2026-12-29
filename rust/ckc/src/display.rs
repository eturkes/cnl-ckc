// The characters that no text of the project may hold, because a reader does not see what the bytes
// say: a terminal obeys a C1 control (U+009B opens an escape sequence), and a bidirectional control
// shows the text around it in another order (contract dsp). The canonical grammar + the table laws
// already refuse the C0 controls + DEL.
pub(crate) fn control(c: char) -> bool {
    matches!(c, '\u{80}'..='\u{9f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}')
}

// The first of them with its byte offset, up to the first byte that is no UTF-8.
pub(crate) fn hidden(bytes: &[u8]) -> Option<(usize, char)> {
    let text = std::str::from_utf8(bytes)
        .or_else(|e| std::str::from_utf8(&bytes[..e.valid_up_to()]))
        .unwrap_or_default();
    text.char_indices().find(|(_, c)| control(*c))
}

// In an ACE text a carriage return that ends no line besides, so one before neither a line feed nor the
// end: the compiler takes one off a line's end alone.
pub(crate) fn hidden_in_ace(bytes: &[u8]) -> Option<(usize, char)> {
    let ends = |at: usize| matches!(bytes.get(at + 1), None | Some(b'\n'));
    let stray = (0..bytes.len()).find(|at| bytes[*at] == b'\r' && !ends(*at));
    hidden(bytes)
        .into_iter()
        .chain(stray.map(|at| (at, '\r')))
        .min()
}

// The first byte that is no UTF-8 or starts such a character.
pub(crate) fn fault(bytes: &[u8]) -> Option<usize> {
    let invalid = || std::str::from_utf8(bytes).err().map(|e| e.valid_up_to());
    hidden(bytes).map(|(at, _)| at).or_else(invalid)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_first_hidden_character_or_bad_byte() {
        let hidden = |c: u32| char::from_u32(c).is_some_and(control);
        let all: Vec<u32> = (0..=0x10_FFFF).filter(|c| hidden(*c)).collect();
        let listed: Vec<u32> = (0x80..=0x9f)
            .chain(0x202a..=0x202e)
            .chain(0x2066..=0x2069)
            .collect();
        assert_eq!(all, listed);
        let at = |s: &[u8]| fault(s);
        assert_eq!(
            at("é νόμος 法律 \u{a0}\u{ad}\u{2028}\u{200f} 📚\t\n\u{1b}".as_bytes()),
            None
        );
        assert_eq!(at("é\u{9b}2J\u{202e}".as_bytes()), Some(2));
        assert_eq!(at("ab\u{2069}".as_bytes()), Some(2));
        assert_eq!(at(b"ab\xff\xc2\x9b"), Some(2));
        assert_eq!(at(b"a\xc2\x9b\xff"), Some(1));
        assert_eq!(at(b"a\xc2"), Some(1));
    }
}
