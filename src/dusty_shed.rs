use std::collections::HashMap;
use std::fs::File;
use std::io::{self, BufRead, BufReader};

fn get_number_to_count_map_from(path: &str) -> io::Result<HashMap<i32, usize>> {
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

    Ok(counts)
}

pub fn get_top_three_occuring_numbers(mut counts: HashMap<i32, usize>) -> io::Result<Vec<i32>> {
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

pub fn get_lowest_three_occuring_numbers(mut counts: HashMap<i32, usize>) -> io::Result<Vec<i32>> {
    let mut least_three: Vec<i32> = Vec::new();

    for _i in [1, 2, 3] {
        let mut item = -1;
        let mut min_count: usize = usize::MAX;

        for (num, count) in &mut counts {
            if count < &mut min_count {
                min_count = *count;
                item = *num;
            }
        }

        if item.lt(&0) {
            println!("There are no numbers in the file at all!");
        } else {
            least_three.push(item);
            counts.remove(&item);
        }
    }

    Ok(least_three)
}

pub fn execute() -> io::Result<()> {
    let path: &str = "files/dustyShed_firstPuzzle.txt";
    let counts = get_number_to_count_map_from(path)?;

    print!("The top three occuring numbers are: ");
    let mut product = 1;
    let mut nums = get_top_three_occuring_numbers(counts.clone())?;

    for x in nums {
        product *= x;
        print!("{x}, ");
    }
    println!("\n The product of the three most occuring numbers are {product}.");

    print!("The least occuring three numbers are: ");
    product = 1;
    nums = get_lowest_three_occuring_numbers(counts.clone())?;

    for x in nums {
        product *= x;
        print!("{x}, ");
    }
    println!("\n The product of the three least occuring numbers are {product}.");

    Ok(())
}
