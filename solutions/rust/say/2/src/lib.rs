const ONES: [&str; 20] = [
    "", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten",
    "eleven", "twelve", "thirteen", "fourteen", "fifteen", "sixteen", "seventeen",
    "eighteen", "nineteen",
];

const TENS: [&str; 10] = [
    "", "", "twenty", "thirty", "forty", "fifty", "sixty", "seventy", "eighty", "ninety",
];

const SCALES: [(u64, &str); 7] = [
    (1_000_000_000_000_000_000, "quintillion"),
    (1_000_000_000_000_000, "quadrillion"),
    (1_000_000_000_000, "trillion"),
    (1_000_000_000, "billion"),
    (1_000_000, "million"),
    (1_000, "thousand"),
    (100, "hundred"),
];

pub fn encode(n: u64) -> String {
    if n == 0 {
        return "zero".to_string();
    }

    let mut parts: Vec<String> = Vec::new();
    let mut remaining = n;

    for (divisor, name) in SCALES {
        let group = remaining / divisor;
        remaining %= divisor;
        if group > 0 {
            parts.push(format!("{} {name}", encode_under_1000(group)));
        }
    }

    if remaining > 0 {
        parts.push(encode_under_1000(remaining));
    }

    parts.join(" ")
}

fn encode_under_1000(n: u64) -> String {
    let mut parts: Vec<String> = Vec::new();

    let hundreds = n / 100;
    if hundreds > 0 {
        parts.push(format!("{} hundred", ONES[hundreds as usize]));
    }

    let rest = (n % 100) as usize;
    match rest {
        0 => {}
        1..=19 => parts.push(ONES[rest].to_string()),
        _ => {
            let tens = TENS[rest / 10];
            let ones = rest % 10;
            if ones == 0 {
                parts.push(tens.to_string());
            } else {
                parts.push(format!("{tens}-{}", ONES[ones]));
            }
        }
    }

    parts.join(" ")
}