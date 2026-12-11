use std::{
    fs::File,
    io::{self, BufRead, BufReader},
};

// this was difficult, but the most important thing was that we don't need to find the actual
// pattern itself but the smalled substring that could potentially create the pattern
fn get_min_instruction(barcode: &str) -> usize {
    let len = barcode.len();

    for i in 1..len {
        let mut pattern: Vec<char> = barcode.chars().take(i).collect();

        let mut code_idx = 0;
        let mut correct_pattern = true;

        while code_idx < len {
            for j in 0..pattern.len() {
                let Some(actual) = barcode.chars().nth(code_idx + j) else {
                    break;
                };

                if actual == '?' {
                    continue;
                } else if pattern.get(j).copied() == Some('?') {
                    if let Some(unknown) = pattern.get_mut(j) {
                        *unknown = actual;
                    }
                } else if actual != pattern.get(j).copied().unwrap() {
                    correct_pattern = false;
                    break;
                }
            }
            if !correct_pattern {
                break;
            }
            code_idx += pattern.len();
        }

        if correct_pattern {
            return i;
        }
    }

    len
}

pub fn execute() -> io::Result<()> {
    let path = "files/perilousPier.txt";
    let file = File::open(path)?;
    let reader = BufReader::new(file);
    let mut codes: Vec<String> = Vec::new();

    let mut instructions = 0;

    for line in reader.lines() {
        let line = line?;
        instructions += get_min_instruction(&line);
        codes.push(line);
    }

    println!("The minimum number of instructions needed to print all the codes is {instructions}.");

    let full_code = codes.concat();

    let actual_min = get_min_instruction(&full_code);
    println!(
        "The actual minimum number of the instructions when we remove all the new lines is {actual_min}."
    );

    Ok(())
}
