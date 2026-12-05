use std::collections::HashMap;
use std::fs;
use std::io;

fn get_distance_for_sequence(seq: &str, order: HashMap<char, i32>) -> i32 {
    let mut current_location = 0;
    let mut distance_travelled = 0;

    for waypoint in seq.chars().filter(|c| !c.is_whitespace()) {
        let val = (order[&waypoint] - current_location + 6) % 6;
        if val.eq(&0) {
            distance_travelled += 6;
        } else {
            distance_travelled += val;
        }
        current_location = order[&waypoint];
    }
    distance_travelled
}

pub fn execute() -> io::Result<()> {
    let path = "files/roboProgram.txt";
    let robo_program = fs::read_to_string(path)?;

    // 114-111-121-103-98-118 ascii order
    let order = ['r', 'o', 'y', 'g', 'b', 'v'];
    let mut values: HashMap<char, i32> = HashMap::new();
    for (i, &ch) in order.iter().enumerate() {
        values.insert(ch, i as i32);
    }

    let distance_travelled = get_distance_for_sequence(&robo_program, values);

    println!("The robot has travelled a total distance of {distance_travelled}");

    Ok(())
}
