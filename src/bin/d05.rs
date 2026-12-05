use std::{collections::HashSet, str::FromStr, time::Instant};
use y26::{args, result};

enum MicrowaveButton {
    Number(u32),
    NumberMul(u32),
    NumberDiv(u32),
    Replace(u32, u32),
    Oct,
    BKSP,
}

impl FromStr for MicrowaveButton {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.as_bytes() {
            [b'[', a, b']'] => Ok(MicrowaveButton::Number(
                (*a as char)
                    .to_digit(10)
                    .ok_or(format!("Cannot parse {a} to number"))?,
            )),
            [b'[', b'*', a, b']'] => Ok(MicrowaveButton::NumberMul(
                (*a as char)
                    .to_digit(10)
                    .ok_or(format!("Cannot parse {a} to number"))?,
            )),
            [b'[', b'/', a, b']'] => Ok(MicrowaveButton::NumberDiv(
                (*a as char)
                    .to_digit(10)
                    .ok_or(format!("Cannot parse {a} to number"))?,
            )),
            [b'[', a, b'-', b'>', b, b']'] => Ok(MicrowaveButton::Replace(
                (*a as char)
                    .to_digit(10)
                    .ok_or(format!("Cannot parse {a} to number"))?,
                (*b as char)
                    .to_digit(10)
                    .ok_or(format!("Cannot parse {a} to number"))?,
            )),
            [b'[', b'o', b'c', b't', b']'] => Ok(MicrowaveButton::Oct),
            [b'[', b'b', b'k', b's', b'p', b']'] => Ok(MicrowaveButton::BKSP),
            _ => Err(format!("Could not parse {s}")),
        }
    }
}

impl MicrowaveButton {
    fn press(&self, current: u32) -> u32 {
        match self {
            MicrowaveButton::Number(a) => {
                if current >= 1000 { 
                    current 
                }
                else if current == 0 {
                    *a
                } else {
                    current * 10 + a
                }
            }
            MicrowaveButton::NumberMul(a) => {
                let result = current * a;
                if result >= 10000 {
                    current
                } else {
                    result
                }
            },
            MicrowaveButton::NumberDiv(a) => current / a,
            MicrowaveButton::Replace(a, b) => current
                .to_string()
                .replace(&a.to_string(), &b.to_string())
                .parse::<u32>()
                .map_err(|_| format!("Invalid replacement {a}->{b} for {current}"))
                .unwrap(),
            MicrowaveButton::Oct => {
                let result = format!("{:o}", current).parse().unwrap();
                if result >= 10000 {
                    current
                } else {
                    result
                }
            }
            MicrowaveButton::BKSP => current / 10,
        }
    }
}

fn find_all_available_digits(buttons: &Vec<MicrowaveButton>) -> HashSet<u32> {
    fn find_iter(current: u32, buttons: &Vec<MicrowaveButton>, seen_numbers: &HashSet<u32>) -> HashSet<u32> {
        let mut seen_numbers = seen_numbers.clone();
        for b in buttons {
            let result = b.press(current);
            if seen_numbers.contains(&result) { continue; }

            seen_numbers.insert(result);
            seen_numbers = find_iter(result, buttons, &seen_numbers);
        }

        seen_numbers
    }

    let mut start = HashSet::new();
    start.insert(0);
    find_iter(0, buttons, &start)
}

const BIN: &str = env!("CARGO_BIN_NAME");

fn main() {
    let args = args(BIN);
    let now = Instant::now();

    let buttons: Vec<MicrowaveButton> = args
        .input
        .replace("\n", "")
        .split(" ")
        .map(|s| s.parse().unwrap())
        .collect();

    let solution: u32 = if !args.second {
        let mut all_results: HashSet<u32> = HashSet::new();
        for b_1 in &buttons {
            all_results.insert(b_1.press(0));
            for b_2 in &buttons {
                all_results.insert(b_2.press(b_1.press(0)));
                for b_3 in &buttons {
                    all_results.insert(b_3.press(b_2.press(b_1.press(0))));
                }
            }
        }
        all_results.iter().sum()
    } else {
        find_all_available_digits(&buttons).iter().sum()
    };

    result(solution, now.elapsed(), &args);
}
