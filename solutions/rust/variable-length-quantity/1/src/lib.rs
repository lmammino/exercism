#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    IncompleteNumber,
}

/// Convert a list of numbers to a stream of bytes encoded with variable length encoding.
pub fn to_bytes(values: &[u32]) -> Vec<u8> {
    values.iter().flat_map(|value| encode_n(*value)).collect()
}

/// Given a stream of bytes, extract all numbers which are encoded in there.
pub fn from_bytes(bytes: &[u8]) -> Result<Vec<u32>, Error> {
    let mut numbers = Vec::new();
    let mut value: u32 = 0;
    let mut in_progress = false;

    for &byte in bytes {
        // 1. Make room for 7 more bits, then put this byte's data bits in.
        value = (value << 7) | (byte & 0x7F) as u32;

        // 2. Check the continuation flag (bit 7).
        if byte & 0x80 != 0 {
            in_progress = true; // more bytes belong to this number
        } else {
            numbers.push(value); // last byte: the number is complete
            value = 0;
            in_progress = false;
        }
    }

    // 3. The input ended while a number was still unfinished.
    if in_progress {
        return Err(Error::IncompleteNumber);
    }

    Ok(numbers)
}

fn encode_n(mut value: u32) -> Vec<u8> {
    let mut res = Vec::new();

    // 1. Take the number apart 7 bits at a time, lowest bits first.
    //    `loop` with the check at the end runs at least once,
    //    so 0 still produces [0x00].
    loop {
        res.push((value & 0x7F) as u8); // keep the lowest 7 bits
        value >>= 7; // drop them, move the next 7 down
        if value == 0 {
            break;
        }
    }

    // 2. We collected lowest-first; the encoding wants highest-first.
    res.reverse();

    // 3. Set the continuation flag on every byte except the last.
    let last = res.len() - 1;
    for byte in &mut res[..last] {
        *byte |= 0x80; // 0x80 -> 10000000
    }

    res
}
