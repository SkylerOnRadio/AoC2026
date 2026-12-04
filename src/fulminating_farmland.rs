use std::fs;
use std::io;

pub fn execute() -> io::Result<()> {
    let path = "files/roboProgram.txt";
    let robo_program = fs::read_to_string(path)?;

    let order = ['r', 'o', 'y', 'g', 'b', 'v'];
    let mut current_location = 0;
    let mut distance_travelled = 0;

    for waypoint in robo_program.chars().filter(|c| !c.is_whitespace()) {
        loop {
            current_location = (current_location + 1) % 6;
            distance_travelled += 1;

            if order[current_location] == waypoint {
                break;
            }
        }
    }

    println!("The robot has travelled a total distance of {distance_travelled}.");

    Ok(())
}
