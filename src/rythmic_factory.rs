use std::{
    collections::{HashSet, VecDeque},
    fs,
    io::{self},
};

fn append(input: &str, value: i32) -> Result<i32, String> {
    if value == 0 {
        let x = input
            .trim()
            .parse::<i32>()
            .map_err(|e| format!("Invalid integer in '{input}': {e}"))?;

        Ok(value + x)
    } else {
        let mut val = value.to_string();
        val.push_str(input.trim());

        let res = val
            .parse::<i32>()
            .map_err(|e| format!("Expected to convert integer, found '{val}' in append. {e}"))?;

        if res > 9999 { Ok(value) } else { Ok(res) }
    }
}

fn backspace(value: i32) -> i32 {
    value / 10
}

fn octal(value: i32) -> i32 {
    let oct_val = format!("{value:o}");
    let res = oct_val.parse::<i32>().unwrap_or_else(|e| {
        eprintln!("Failed to parse octal string '{oct_val}': {e}");
        0
    });

    if res > 9999 { value } else { res }
}

fn change_digits(input: &str, value: i32) -> Result<i32, String> {
    let val = value.to_string();

    let (target, replce_with) = input
        .split_once("->")
        .ok_or_else(|| format!("Expected x->y, got '{input}'"))?;

    let result = &val.replace(target, replce_with);

    result
        .parse::<i32>()
        .map_err(|e| format!("Expected to convert integer, found '{result}' in change_digits. {e}"))
}

fn multiply(value: i32, input: &str) -> Result<i32, String> {
    let x = input
        .strip_prefix('*')
        .ok_or_else(|| format!("Expected to find '*(integer_value)' found '{input}'"))?;

    let y = x
        .parse::<i32>()
        .map_err(|e| format!("Expected integer, found '{x}' in multiply. {e}"))?;

    let res = value * y;

    if res > 9999 { Ok(value) } else { Ok(res) }
}

fn divide(value: i32, input: &str) -> Result<i32, String> {
    let x = input
        .strip_prefix('/')
        .ok_or_else(|| format!("Expected to find '[*(integer_value)]' found '{input}'"))?;

    let y = x
        .parse::<i32>()
        .map_err(|e| format!("Expected integer, found '{x}' in multiply. {e}"))?;

    let res = value / y;
    if res > 9999 { Ok(value) } else { Ok(res) }
}

fn remove_brackets(input: &str) -> Result<&str, String> {
    input
        .trim()
        .strip_prefix('[')
        .and_then(|s| s.strip_suffix(']'))
        .map(str::trim)
        .ok_or_else(|| format!("Expected '[..]' got '{input}'"))
}

fn apply_step(value: i32, token: &str) -> Result<i32, String> {
    match token {
        "oct" => Ok(octal(value)),
        "bksp" => Ok(backspace(value)),
        "null" => Ok(value),
        _ if token.contains("*") => multiply(value, token),
        _ if token.contains("/") => divide(value, token),
        _ if token.contains("->") => change_digits(token, value),
        _ => append(token, value),
    }
}

fn get_value(inputs: Vec<&str>) -> io::Result<i32> {
    let mut value = 0;

    for input in inputs {
        value =
            apply_step(value, input).map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
    }

    Ok(value)
}

fn sum_all_possible_values(inputs: Vec<&str>) -> io::Result<i32> {
    let mut queue: VecDeque<i32> = VecDeque::new();
    let mut seen: HashSet<i32> = HashSet::new();

    queue.push_back(0);
    seen.insert(0);

    while let Some(front) = queue.pop_front() {
        for &input in &inputs {
            let val = apply_step(front, input)
                .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;

            if seen.contains(&val) {
                continue;
            } else {
                queue.push_back(val);
                seen.insert(val);
            }
        }
    }

    let sum = seen.iter().sum();
    Ok(sum)
}

pub fn execute() -> io::Result<()> {
    let path = "files/rythmicFactory.txt";
    let file = fs::read_to_string(path)?;
    let mut buttons: Vec<&str> = file.split_whitespace().collect();

    for input in buttons.iter_mut() {
        let next =
            remove_brackets(input).map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
        *input = next;
    }

    buttons.push("null");

    let mut values: HashSet<i32> = HashSet::new();

    for first in &buttons {
        for second in &buttons {
            for third in &buttons {
                let input = vec![*first, *second, *third];
                let value = get_value(input)?;
                values.insert(value);
            }
        }
    }

    let mut sum = 0;
    for value in values {
        sum += value;
    }

    println!("The sum of all possible distinct values is {sum}.");

    let ans = sum_all_possible_values(buttons)?;
    println!(
        "If we could any number of buttons then the lenght of the sum of all distince values is {ans}."
    );

    Ok(())
}

// this was a long one, mostly having to understand how the error system in rust works. Mostly easy
// code just lenghty
