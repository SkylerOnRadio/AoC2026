mod dusty_shed;
mod fulminating_farmland;
use std::io;

fn main() -> io::Result<()> {
    println!("Day 1 ---------- Dusty Shed");
    dusty_shed::execute()?;
    println!();

    println!("Day 2 ---------- Fulminating Farmland");
    fulminating_farmland::execute()?;
    println!();

    Ok(())
}
