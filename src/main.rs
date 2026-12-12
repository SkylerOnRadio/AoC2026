mod dusty_shed;
mod foggy_forest;
mod fulminating_farmland;
mod perilous_pier;
mod rythmic_factory;
use std::{env, io};

fn main() -> io::Result<()> {
    let args: Vec<String> = env::args().collect();

    if args.len() > 1 {
        match args.get(1).map(|s| s.as_str()) {
            Some("1") => dusty_shed::execute()?,
            Some("2") => fulminating_farmland::execute()?,
            Some("3") => foggy_forest::execute()?,
            Some("4") => perilous_pier::execute()?,
            Some("5") => rythmic_factory::execute()?,
            None => println!("This should never be reached"),
            _ => println!("Enter which day's program to run to only run that day's program"),
        }
        return Ok(());
    }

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

    println!("Day 5 ---------- Rhythmic Factory");
    rythmic_factory::execute()?;
    println!();

    Ok(())
}
