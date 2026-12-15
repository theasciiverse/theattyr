//! The VT100's character sets, which the `vt100` crate does not implement.
//!
//! Many animations draw with the DEC Special Graphics set: `ESC ( 0` puts it
//! in G0, `ESC ) 0` in G1, and Shift Out (SO) and Shift In (SI) switch
//! between G0 and G1. In that set `q` draws a horizontal line, `x` a
//! vertical one, `l` a corner, and so on. [`Charsets`] follows that state
//! through the byte stream and turns those characters into their Unicode
//! equivalents, so the parser after it only ever sees text it can draw.

/// Which characters a G0 or G1 slot holds.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Set {
    /// US ASCII (`B`, and the VT100's standard ROM `1`).
    #[default]
    Ascii,
    /// UK: as ASCII, but `#` is the pound sign (`A`).
    Uk,
    /// DEC Special Graphics (`0`, and the alternate ROM's graphics `2`).
    Graphics,
}

/// Where the parser is within an escape sequence.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum State {
    #[default]
    Ground,
    /// After ESC.
    Escape,
    /// After `ESC (` or `ESC )`: the next byte names the set (G0 or G1).
    Designate { g1: bool },
    /// Inside a control sequence (`ESC [` ... final byte).
    Csi,
    /// After ESC and an intermediate byte other than `(` and `)`.
    EscapeIntermediate,
}

/// Tracks the VT100's character sets across the stream.
#[derive(Clone, Debug)]
pub struct Charsets {
    g0: Set,
    g1: Set,
    /// Shift Out is in effect: G1 is the active set.
    shifted: bool,
    state: State,
}

impl Default for Charsets {
    /// G0 holds ASCII and G1 the graphics, as on the Linux console: some
    /// animations (xmas-04.vt) Shift Out to G1 without ever setting it.
    fn default() -> Self {
        Self {
            g0: Set::Ascii,
            g1: Set::Graphics,
            shifted: false,
            state: State::Ground,
        }
    }
}

impl Charsets {
    /// Translates a chunk of the stream. State carries over between calls,
    /// so a sequence split across two chunks is still read whole.
    pub fn translate(&mut self, input: &[u8]) -> Vec<u8> {
        let mut out = Vec::with_capacity(input.len());
        for &byte in input {
            match self.state {
                State::Ground => match byte {
                    // held back until the next byte says whether it starts a
                    // designation, which is consumed here
                    0x1b => self.state = State::Escape,
                    0x0e => self.shifted = true,
                    0x0f => self.shifted = false,
                    0x20..=0x7e => {
                        let set = if self.shifted { self.g1 } else { self.g0 };
                        push_char(&mut out, set, byte);
                    }
                    _ => out.push(byte),
                },
                State::Escape => match byte {
                    b'(' => self.state = State::Designate { g1: false },
                    b')' => self.state = State::Designate { g1: true },
                    b'[' => {
                        self.state = State::Csi;
                        out.extend_from_slice(&[0x1b, byte]);
                    }
                    0x20..=0x2f => {
                        self.state = State::EscapeIntermediate;
                        out.extend_from_slice(&[0x1b, byte]);
                    }
                    // a second ESC cancels the first
                    0x1b => out.push(0x1b),
                    _ => {
                        self.state = State::Ground;
                        out.extend_from_slice(&[0x1b, byte]);
                    }
                },
                State::Designate { g1 } => {
                    let set = match byte {
                        b'0' | b'2' => Set::Graphics,
                        b'A' => Set::Uk,
                        _ => Set::Ascii,
                    };
                    if g1 {
                        self.g1 = set;
                    } else {
                        self.g0 = set;
                    }
                    self.state = State::Ground;
                }
                State::Csi => {
                    out.push(byte);
                    if (0x40..=0x7e).contains(&byte) {
                        self.state = State::Ground;
                    }
                }
                State::EscapeIntermediate => {
                    out.push(byte);
                    if !(0x20..=0x2f).contains(&byte) {
                        self.state = State::Ground;
                    }
                }
            }
        }
        out
    }
}

/// Writes one printable character as the given set shows it.
fn push_char(out: &mut Vec<u8>, set: Set, byte: u8) {
    let c = match (set, byte) {
        (Set::Uk, b'#') => '£',
        (Set::Graphics, 0x5f..=0x7e) => GRAPHICS[(byte - 0x5f) as usize],
        _ => {
            out.push(byte);
            return;
        }
    };
    let mut buf = [0; 4];
    out.extend_from_slice(c.encode_utf8(&mut buf).as_bytes());
}

/// DEC Special Graphics for 0x5f to 0x7e, as the VT100 draws them.
const GRAPHICS: [char; 32] = [
    ' ', '◆', '▒', '␉', '␌', '␍', '␊', '°', '±', '␤', '␋', '┘', '┐', '┌', '└', '┼', '⎺', '⎻', '─',
    '⎼', '⎽', '├', '┤', '┴', '┬', '│', '≤', '≥', 'π', '≠', '£', '·',
];

#[cfg(test)]
mod tests {
    use super::*;

    fn run(input: &[u8]) -> String {
        String::from_utf8(Charsets::default().translate(input)).unwrap()
    }

    #[test]
    fn g0_graphics() {
        assert_eq!(run(b"\x1b(0lqk\x1b(Bq"), "┌─┐q");
    }

    #[test]
    fn g1_with_shift_out_and_in() {
        assert_eq!(run(b"\x1b)0x\x0ex\x0fx"), "x│x");
    }

    #[test]
    fn control_sequences_pass_untouched() {
        // the final bytes l and q of these sequences are not graphics
        assert_eq!(run(b"\x1b(0\x1b[?25l\x1b[1q"), "\x1b[?25l\x1b[1q");
    }

    #[test]
    fn state_carries_across_chunks() {
        let mut c = Charsets::default();
        let mut out = c.translate(b"\x1b");
        out.extend(c.translate(b"(0q"));
        assert_eq!(String::from_utf8(out).unwrap(), "─");
    }

    #[test]
    fn g1_defaults_to_graphics() {
        assert_eq!(run(b"\x0eq\x0fq"), "─q");
    }

    #[test]
    fn uk_pound() {
        assert_eq!(run(b"\x1b(A#"), "£");
    }
}
