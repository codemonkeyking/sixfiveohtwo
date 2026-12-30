//! Packets of Digital Command Control (ADR 0201), as the standards of the NMRA have
//! them: S-9.2 for all, and S-9.2.1 for turnouts. A packet is its bytes, of which
//! the last is the exclusive or of the others. This crate knows nothing of the
//! machine, of a line or of a make of command station.

/// The number of the last turnout. The address after it is for all turnouts at once.
pub const TURNOUTS: u16 = 2040;

/// Has every engine stop at once.
pub const STOP: [u8; 3] = [0x00, 0x71, 0x71];

/// What a packet says.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Packet {
    Idle,
    /// Every engine is to stop, at once.
    Stop,
    /// The output of a turnout for closed or thrown goes on or off.
    Turnout {
        number: u16,
        closed: bool,
        on: bool,
    },
    /// A good packet for something else, such as an engine.
    Other,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fault {
    /// It has fewer than three bytes or more than six.
    Length(usize),
    /// The exclusive or of its bytes, which is not zero.
    Check(u8),
}

/// Reads a packet with its last byte.
pub fn read(packet: &[u8]) -> Result<Packet, Fault> {
    if !(3..=6).contains(&packet.len()) {
        return Err(Fault::Length(packet.len()));
    }
    let check = packet.iter().fold(0, |sum, b| sum ^ b);
    if check != 0 {
        return Err(Fault::Check(check));
    }
    Ok(match *packet {
        [0xff, 0x00, _] => Packet::Idle,
        // 01DC000S: S stops the motors at once, and D and C are about a direction.
        [0x00, what, _] if what & 0b1100_1111 == 0b0100_0001 => Packet::Stop,
        // 10AAAAAA 1aaaCDDR: aaa are the high bits of the address, turned over.
        [low, high, _] if low >> 6 == 0b10 && high >> 7 == 1 => {
            let decoder = u16::from(!high & 0x70) << 2 | u16::from(low & 0x3f);
            if !(1..=TURNOUTS / 4).contains(&decoder) {
                return Ok(Packet::Other);
            }
            Packet::Turnout {
                number: (decoder - 1) * 4 + u16::from(high >> 1 & 3) + 1,
                closed: high & 1 != 0,
                on: high & 8 != 0,
            }
        }
        _ => Packet::Other,
    })
}

/// Builds the packet for a turnout, or none when there is no such number.
pub fn turnout(number: u16, closed: bool, on: bool) -> Option<[u8; 3]> {
    if !(1..=TURNOUTS).contains(&number) {
        return None;
    }
    let (decoder, pair) = ((number - 1) / 4 + 1, (number - 1) % 4);
    let low = 0x80 | (decoder & 0x3f) as u8;
    let high = 0x80
        | (!(decoder >> 2) & 0x70) as u8
        | u8::from(on) << 3
        | (pair as u8) << 1
        | u8::from(closed);
    Some([low, high, low ^ high])
}

/// The bytes of a line of text such as `81 F8 79`, without a comment behind `#`.
/// The error is the word that is no byte.
pub fn parse(line: &str) -> Result<Vec<u8>, String> {
    let line = line.split('#').next().unwrap_or_default();
    let byte = |word: &str| {
        let digits = word.len() <= 2 && word.bytes().all(|b| b.is_ascii_hexdigit());
        let byte = u8::from_str_radix(word, 16).ok().filter(|_| digits);
        byte.ok_or_else(|| word.to_owned())
    };
    line.split_whitespace().map(byte).collect()
}

/// A packet as a line of text.
pub fn format(packet: &[u8]) -> String {
    let words: Vec<_> = packet.iter().map(|b| format!("{b:02X}")).collect();
    words.join(" ") + "\n"
}
