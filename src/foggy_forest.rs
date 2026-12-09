use std::{
    fs::File,
    io::{self, BufRead, BufReader},
};

fn get_tree_growth_pattern(path: &str) -> io::Result<Vec<String>> {
    let mut input: Vec<String> = Vec::new();

    let file = File::open(path)?;
    let reader = BufReader::new(file);

    for line in reader.lines() {
        let line = line?;
        input.push(line.to_string());
    }

    Ok(input)
}

fn get_grid_aligned_squares(tree_pattern: Vec<String>) -> i32 {
    let mut squares = 0;

    for (index, row) in tree_pattern.iter().enumerate() {
        for (pid, _plot) in row.chars().enumerate().filter(|(_id, c)| *c == '#') {
            for (tid, _test) in row
                .chars()
                .enumerate()
                .skip(pid + 1)
                .filter(|(_id, c)| *c == '#')
            {
                let distance = tid - pid;

                if let Some(target_row) = tree_pattern.get(index + distance)
                    && (target_row.chars().nth(pid) == Some('#'))
                    && (target_row.chars().nth(tid) == Some('#'))
                {
                    squares += 1;
                }
            }
        }
    }
    squares
}

pub fn execute() -> io::Result<()> {
    let path = "files/foggyForest.txt";
    let tree_pattern = get_tree_growth_pattern(path)?;

    let squares = get_grid_aligned_squares(tree_pattern);
    println!("The tree pattern contains {squares} squares.");

    Ok(())
}
