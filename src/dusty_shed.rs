use std::collections::HashMap;
use std::fs::File;
use std::io::{self, BufRead, BufReader};

fn get_three_most_appearing_numbers(path: &str) -> io::Result<Vec<i32>> {
    let file = File::open(path)?;
    let reader = BufReader::new(file);

    let mut counts: HashMap<i32, usize> = HashMap::new();

    for line in reader.lines() {
        let line = line?;
        let num: i32 = line
            .trim()
            .parse()
            .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;

        let entry = counts.entry(num).or_insert(0);
        *entry += 1;
    }

    let mut top_three: Vec<i32> = Vec::new();

    for _i in [1, 2, 3] {
        let mut item = -1;
        let mut max_count: usize = 0;

        for (num, count) in &mut counts {
            if count > &mut max_count {
                max_count = *count;
                item = *num;
            }
        }

        if item.lt(&0) {
            print!("There are no numbers that appear at all.")
        } else {
            top_three.push(item);
            counts.remove(&item);
        }
    }

    Ok(top_three)
}

pub fn execute() -> io::Result<()> {
    let path: &str = "files/dustyShed_firstPuzzle.txt";
    let nums = get_three_most_appearing_numbers(path)?;

    print!("The top three numbers are: ");
    let mut product = 1;
    for x in nums {
        product *= x;
        print!("{x}, ");
    }

    println!("\n The product of the three numbers are {product}.");
    Ok(())
}

// go through each line, get the number and figure out how many times it appeared
// hash map - easy way
// array - stupid way
