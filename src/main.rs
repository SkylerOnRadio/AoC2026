mod dusty_shed;
mod foggy_forest;
mod fulminating_farmland;
mod perilous_pier;
use std::io;

fn main() -> io::Result<()> {
    println!("Day 1 ---------- Dusty Shed");
    dusty_shed::execute()?;
    println!();

    println!("Day 2 ---------- Fulminating Farmland");
    fulminating_farmland::execute()?;
    println!();

    println!("Day 3 ---------- Foggy Forest");
    foggy_forest::execute()?;
    println!();

    println!("Day 4 ---------- Perilious Pier");
    perilous_pier::execute()?;
    println!();

    Ok(())
}
