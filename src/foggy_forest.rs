use std::{
    collections::{HashMap, HashSet},
    fs::File,
    io::{self, BufRead, BufReader},
};

#[derive(Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Clone, Copy)]
struct Coord {
    row: i32,
    col: i32,
}

impl Coord {
    fn new(row: i32, col: i32) -> Self {
        Self { row, col }
    }
}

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

fn get_grid_aligned_squares(tree_pattern: &HashMap<Coord, bool>) -> i32 {
    let mut squares = 0;

    for plot_coord in tree_pattern.keys() {
        for candidate in tree_pattern.keys() {
            if plot_coord.row != candidate.row || candidate.col <= plot_coord.col {
                continue;
            }

            let distance = candidate.col - plot_coord.col;

            let bottom_left = Coord::new(plot_coord.row + distance, plot_coord.col);
            let bottom_right = Coord::new(plot_coord.row + distance, candidate.col);

            if let Some(_bl_exists) = tree_pattern.get(&bottom_left)
                && let Some(_br_exists) = tree_pattern.get(&bottom_right)
            {
                squares += 1;
            }
        }
    }

    squares
}

fn get_all_squares(tree_pattern: &HashMap<Coord, bool>) -> i32 {
    let mut unique_squares: HashSet<[Coord; 4]> = HashSet::new();

    for &plot in tree_pattern.keys() {
        for &candidate in tree_pattern.keys() {
            if plot == candidate {
                continue;
            }

            let vrow = plot.row - candidate.row;
            let vcol = plot.col - candidate.col;

            let bottom_right = Coord::new(plot.row + vcol, plot.col - vrow);
            let bottom_left = Coord::new(bottom_right.row - vrow, bottom_right.col - vcol);

            if let Some(_bl_exists) = tree_pattern.get(&bottom_left)
                && let Some(_br_exists) = tree_pattern.get(&bottom_right)
            {
                let mut corners = [candidate, bottom_right, bottom_left, plot];
                corners.sort_unstable();
                unique_squares.insert(corners);
            }
        }
    }

    unique_squares.len() as i32
}

pub fn execute() -> io::Result<()> {
    let path = "files/foggyForest.txt";
    let tree_pattern = get_tree_growth_pattern(path)?;

    let mut trees: HashMap<Coord, bool> = HashMap::new();

    for (rid, row) in tree_pattern.iter().enumerate() {
        for (cid, _col) in row.chars().enumerate().filter(|c| c.1 == '#') {
            trees.insert(Coord::new(rid as i32, cid as i32), true);
        }
    }

    let squares = get_grid_aligned_squares(&trees);
    println!("The tree pattern contains {squares} squares.");

    let rotated_squares = get_all_squares(&trees);
    println!("The tree patterns including rotated squares contains {rotated_squares} squares.");

    Ok(())
}
