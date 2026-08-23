use std::{collections::HashMap, sync::OnceLock};

static BASE: OnceLock<HashMap<u64, &'static str>> = OnceLock::new();
static UNITS: OnceLock<HashMap<u64, &'static str>> = OnceLock::new();
static UNIT_DIVS: [u64; 7] = [
    1_000_000_000_000_000_000,
    1_000_000_000_000_000,
    1_000_000_000_000,
    1_000_000_000,
    1_000_000,
    1_000,
    100,
];

fn get_base() -> &'static HashMap<u64, &'static str> {
    BASE.get_or_init(|| {
        HashMap::from([
            (1, "one"),
            (2, "two"),
            (3, "three"),
            (4, "four"),
            (5, "five"),
            (6, "six"),
            (7, "seven"),
            (8, "eight"),
            (9, "nine"),
            (10, "ten"),
            (11, "eleven"),
            (12, "twelve"),
            (13, "thirteen"),
            (14, "fourteen"),
            (15, "fifteen"),
            (16, "sixteen"),
            (17, "seventeen"),
            (18, "eighteen"),
            (19, "nineteen"),
            (20, "twenty"),
            // ...
            (30, "thirty"),
            // ...
            (40, "forty"),
            // ...
            (50, "fifty"),
            // ...
            (60, "sixty"),
            // ...
            (70, "seventy"),
            // ...
            (80, "eighty"),
            // ...
            (90, "ninety"),
        ])
    })
}

fn get_units() -> &'static HashMap<u64, &'static str> {
    UNITS.get_or_init(|| {
        HashMap::from([
            (100_u64, "hundred"),
            (1_000, "thousand"),
            (1_000_000, "million"),
            (1_000_000_000, "billion"),
            (1_000_000_000_000, "trillion"),
            (1_000_000_000_000_000, "quadrillion"),
            (1_000_000_000_000_000_000, "quintillion"),
            // "eighteen quintillion four hundred forty-six quadrillion seven hundred forty-four trillion seventy-three billion seven hundred nine million five hundred fifty-one thousand six hundred fifteen"
        ])
    })
}

pub fn encode(n: u64) -> String {
    if n == 0 {
        return "zero".to_string();
    }

    let base = get_base();
    let units = get_units();
    let mut s: Vec<String> = vec![];

    let mut r = n;
    for d in UNIT_DIVS {
        let unit = units.get(&d).unwrap();
        let p = r / d;
        r -= p * d;
        if let Some(part) = encode_part(p, base, unit) {
            s.push(part);
        }
    }

    if let Some(part) = encode_part(r, base, "") {
        s.push(part);
    }

    s.join(" ")
}

fn encode_part(mut n: u64, base: &HashMap<u64, &str>, unit: &str) -> Option<String> {
    if n == 0 {
        return None;
    }

    let mut s: Vec<String> = vec![];

    let d = n / 100;
    if d > 0 {
        let v = base.get(&d).unwrap();
        s.push(format!("{v} hundred"));
    }
    n -= d * 100;

    if n <= 20 {
        let v = base.get(&n).unwrap();
        s.push(v.to_string());
    } else {
        let d = (n / 10) * 10;
        let r = n - d;
        let v = base.get(&d).unwrap();
        let v2 = base.get(&r);
        match v2 {
            None => {
                s.push(v.to_string());
            }
            Some(digit) => {
                s.push(format!("{v}-{digit}"));
            }
        }
    }
    if !unit.is_empty() {
        s.push(unit.to_string());
    }

    Some(s.join(" "))
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_encode() {
        encode(18_446_744_073_709_551_615);
    }
}
