use std::{collections::HashSet, str::FromStr};

use itertools::{Itertools, repeat_n};

enum Button {
    Append(u64),
    Multiply(u64),
    Divide(u64),
    Replace(u64, u64),
    Octal,
    Backspace,
}

impl Button {
    fn operate(&self, value: u64) -> u64 {
        let new_value = match self {
            Button::Append(a) => value * 10 + a,
            Button::Multiply(a) => value * a,
            Button::Divide(a) => value / a,
            Button::Replace(a, b) => value
                .to_string()
                .replace(&a.to_string(), &b.to_string())
                .parse()
                .expect("Operate did not return a number"),
            Button::Octal => {
                if value == 0 {
                    return 0;
                }

                let mut value = value;
                let mut digits = vec![];
                while value > 0 {
                    digits.push(value % 8);
                    value /= 8;
                }
                digits.reverse();

                digits
                    .into_iter()
                    .map(|digit| digit.to_string())
                    .collect::<String>()
                    .parse()
                    .expect("Operate did not return a number")
            }
            Button::Backspace => value / 10,
        };

        if new_value >= 10_000 {
            value
        } else {
            new_value
        }
    }
}

impl FromStr for Button {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let contents = &s[1..s.len() - 1];
        if let Ok(digit) = contents.parse::<u64>() {
            Ok(Button::Append(digit))
        } else if contents.chars().nth(0) == Some('*')
            && let Some(digit) = contents.chars().nth(1).and_then(|c| c.to_digit(10))
        {
            Ok(Button::Multiply(digit.into()))
        } else if contents.chars().nth(0) == Some('/')
            && let Some(digit) = contents.chars().nth(1).and_then(|c| c.to_digit(10))
        {
            Ok(Button::Divide(digit.into()))
        } else if contents[1..=2] == *"->"
            && let Some(from) = contents.chars().nth(0).and_then(|c| c.to_digit(10))
            && let Some(to) = contents.chars().nth(3).and_then(|c| c.to_digit(10))
        {
            Ok(Button::Replace(from.into(), to.into()))
        } else if contents == "oct" {
            Ok(Button::Octal)
        } else if contents == "bksp" {
            Ok(Button::Backspace)
        } else {
            Err(format!("Invalid button {}", contents))
        }
    }
}

pub fn part_1(contents: &str) -> Result<u64, String> {
    let buttons = contents
        .trim()
        .split(' ')
        .map(|button| button.parse::<Button>())
        .collect::<Result<Vec<_>, _>>()?;

    let mut times = HashSet::new();

    for i in 1..=3 {
        times.extend(
            repeat_n(&buttons, i)
                .multi_cartesian_product()
                .map(|buttons| buttons.iter().fold(0, |acc, button| button.operate(acc))),
        );
    }
    Ok(times.iter().sum())
}

pub fn part_2(contents: &str) -> Result<u64, String> {
    let buttons = contents
        .trim()
        .split(' ')
        .map(|button| button.parse::<Button>())
        .collect::<Result<Vec<_>, _>>()?;

    let mut times = HashSet::new();
    times.insert(0);

    let mut times_to_check = times.clone();
    while !times_to_check.is_empty() {
        let new_times = times_to_check
            .iter()
            .flat_map(|time| {
                buttons
                    .iter()
                    .map(|button| button.operate(*time))
                    .filter(|time| !times.contains(time))
            })
            .collect::<HashSet<_>>();

        times.extend(new_times.clone());
        times_to_check = new_times;
    }

    Ok(times.iter().sum())
}
