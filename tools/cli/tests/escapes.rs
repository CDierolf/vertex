//! A second computation of the escaped path in a header (section 6.2,
//! "Escapes in a diagnostic"), written from the specification's three
//! rules and its table, with its own UTF-8 decoder, and compared with what
//! the command writes for file names of random bytes.

mod common;

use common::{Scratch, run_in};
use std::collections::HashMap;
use std::ffi::OsStr;
use std::os::unix::ffi::OsStrExt;

/// The characters of the table in section 6.2, as ranges of code points.
const TABLE: [(u32, u32); 13] = [
    (0x5c, 0x5c),
    (0x00, 0x1f),
    (0x7f, 0x9f),
    (0x2028, 0x2029),
    (0x061c, 0x061c),
    (0x200e, 0x200f),
    (0x202a, 0x202e),
    (0x2066, 0x206f),
    (0x200b, 0x200d),
    (0x2060, 0x2064),
    (0xfeff, 0xfeff),
    // The two rows above with nothing in between, written again so that a
    // mistake in one of them alone is not hidden.
    (0x200b, 0x200f),
    (0x2028, 0x202e),
];

fn in_table(code_point: u32) -> bool {
    TABLE
        .iter()
        .any(|&(first, last)| (first..=last).contains(&code_point))
}

/// The length and code point of the well-formed UTF-8 sequence at the start
/// of `bytes`, by Table 3-7 of the Unicode Standard, or `None`.
fn well_formed(bytes: &[u8]) -> Option<(usize, u32)> {
    let lead = *bytes.first()?;
    let (length, second, initial) = match lead {
        0x00..=0x7f => return Some((1, u32::from(lead))),
        0xc2..=0xdf => (2, 0x80..=0xbf, lead & 0x1f),
        0xe0 => (3, 0xa0..=0xbf, lead & 0x0f),
        0xe1..=0xec | 0xee..=0xef => (3, 0x80..=0xbf, lead & 0x0f),
        0xed => (3, 0x80..=0x9f, lead & 0x0f),
        0xf0 => (4, 0x90..=0xbf, lead & 0x07),
        0xf1..=0xf3 => (4, 0x80..=0xbf, lead & 0x07),
        0xf4 => (4, 0x80..=0x8f, lead & 0x07),
        _ => return None,
    };
    let rest = bytes.get(1..length)?;
    if !second.contains(&rest[0]) || rest[1..].iter().any(|byte| !(0x80..=0xbf).contains(byte)) {
        return None;
    }
    let code_point = rest.iter().fold(u32::from(initial), |value, byte| {
        (value << 6) | u32::from(byte & 0x3f)
    });
    Some((length, code_point))
}

/// The path as section 6.2 says a header writes it.
fn reference(path: &[u8]) -> String {
    let mut written = String::new();
    let mut at = 0;
    while at < path.len() {
        match well_formed(&path[at..]) {
            Some((length, code_point)) => {
                if in_table(code_point) {
                    written.push_str(&format!("\\u{{{code_point:x}}}"));
                } else {
                    written.push(char::from_u32(code_point).expect("a scalar value"));
                }
                at += length;
            }
            None => {
                written.push_str(&format!("\\x{{{:02x}}}", path[at]));
                at += 1;
            }
        }
    }
    written
}

/// Reads a written path back into its bytes: the property the section
/// promises of the written form.
fn read_back(written: &str) -> Vec<u8> {
    let mut bytes = Vec::new();
    let mut rest = written;
    while let Some(character) = rest.chars().next() {
        if character == '\\' {
            let close = rest.find('}').expect("an escape ends with a brace");
            let digits = &rest[3..close];
            let value = u32::from_str_radix(digits, 16).expect("hexadecimal");
            if rest.as_bytes()[1] == b'x' {
                bytes.push(u8::try_from(value).expect("one byte"));
            } else {
                let decoded = char::from_u32(value).expect("a character");
                bytes.extend_from_slice(decoded.encode_utf8(&mut [0; 4]).as_bytes());
            }
            rest = &rest[close + 1..];
        } else {
            bytes.extend_from_slice(character.encode_utf8(&mut [0; 4]).as_bytes());
            rest = &rest[character.len_utf8()..];
        }
    }
    bytes
}

/// A small generator that gives the same names every run.
struct Random(u64);

impl Random {
    fn below(&mut self, bound: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        usize::try_from(self.0 % u64::try_from(bound).expect("fits")).expect("fits")
    }
}

/// Pieces of names: ASCII, every row of the table, characters near the
/// rows, other non-ASCII, and bytes that are never well-formed.
const PIECES: [&[u8]; 24] = [
    b"a",
    b"Z",
    b"0",
    b".",
    b" ",
    b"-",
    b"\\",
    b"u{1b}",
    b"\x1b",
    b"\n",
    b"\x7f",
    "\u{85}".as_bytes(),
    "\u{9f}".as_bytes(),
    "\u{a0}".as_bytes(),
    "\u{2028}".as_bytes(),
    "\u{202e}".as_bytes(),
    "\u{2065}".as_bytes(),
    "\u{2066}".as_bytes(),
    "\u{fefe}".as_bytes(),
    "\u{feff}".as_bytes(),
    "é中🦀".as_bytes(),
    b"\xe2\x82",
    b"\xed\xa0\x80",
    b"\xf4\x90\x80\x80",
];

fn random_name(random: &mut Random) -> Vec<u8> {
    let mut name = b"n".to_vec();
    for _ in 0..1 + random.below(12) {
        if random.below(4) == 0 {
            // Any byte but the separator and NUL.
            let byte = u8::try_from(1 + random.below(255)).expect("a byte");
            name.push(if byte == b'/' { b'+' } else { byte });
        } else {
            name.extend_from_slice(PIECES[random.below(PIECES.len())]);
        }
    }
    name
}

#[test]
fn the_reference_agrees_with_the_examples_of_the_specification() {
    assert_eq!(reference(b"a\\u{1b}"), "a\\u{5c}u{1b}");
    assert_eq!(reference(b"a\x1b"), "a\\u{1b}");
    assert_eq!(reference(b"\xe2\x82"), "\\x{e2}\\x{82}");
    assert_eq!(reference("é \u{202e}".as_bytes()), "é \\u{202e}");
}

#[test]
fn random_file_names_are_written_as_the_specification_says() {
    let scratch = Scratch::new();
    let mut random = Random(0x0010_E5CA_9E5E_ED01);
    let mut seen: HashMap<String, Vec<u8>> = HashMap::new();
    let mut escaped_bytes = 0;
    for _ in 0..400 {
        let name = random_name(&mut random);
        if seen.values().any(|other| *other == name) {
            continue;
        }
        let path = OsStr::from_bytes(&name);
        scratch.write(path, "@");
        let written = reference(&name);
        escaped_bytes += written.matches("\\x{").count();

        let run = run_in(scratch.path(), [OsStr::new("check"), path]);

        run.assert_rejected(&written, (1, 1), "invalid-token", &format!("{name:?}"));
        assert_eq!(run.lines().len(), 1, "{name:?}");
        assert_eq!(read_back(&written), name, "{written}");
        if let Some(other) = seen.insert(written.clone(), name.clone()) {
            panic!("{other:?} and {name:?} are both written {written}");
        }
        std::fs::remove_file(scratch.join(path)).expect("the source is removed");
    }
    assert!(seen.len() >= 390, "only {} names", seen.len());
    assert!(
        escaped_bytes >= 100,
        "only {escaped_bytes} bytes written as \\x"
    );
}
