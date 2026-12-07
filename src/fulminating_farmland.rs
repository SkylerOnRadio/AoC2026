use std::collections::HashMap;
use std::fs;
use std::io;

fn get_distance_for_sequence(seq: &Vec<char>, order: &HashMap<char, i32>) -> i32 {
    let mut current_location = 6;
    let mut distance_travelled = 0;

    for waypoint in seq {
        let val = (order[waypoint] - current_location + 6) % 6;
        if val.eq(&0) {
            distance_travelled += 6;
        } else {
            distance_travelled += val;
        }
        current_location = order[waypoint];
    }
    distance_travelled
}

fn get_largest_distance_seq(mut seq: Vec<char>, values: &HashMap<char, i32>) -> Vec<char> {
    for _i in 0..seq.len() {
        for j in 0..(seq.len() - 1) {
            if values[&seq[j]] < values[&seq[j + 1]] {
                seq.swap(j, j + 1);
            }
        }
    }
    seq
}

fn get_robo_program(path: &str) -> io::Result<Vec<char>> {
    let string = fs::read_to_string(path)?;
    let mut robo_program: Vec<char> = Vec::new();

    for letter in string.chars().filter(|c| !c.is_whitespace()) {
        robo_program.push(letter);
    }

    Ok(robo_program)
}

pub fn execute() -> io::Result<()> {
    let path = "files/roboProgram.txt";
    let robo_program = get_robo_program(path)?;

    // 114-111-121-103-98-118 ascii order
    let mut values: HashMap<char, i32> = HashMap::new();
    values.insert('o', 1);
    values.insert('y', 2);
    values.insert('g', 3);
    values.insert('b', 4);
    values.insert('v', 5);
    values.insert('r', 6);

    let mut distance_travelled = get_distance_for_sequence(&robo_program, &values);
    println!("The robot has travelled a total distance of {distance_travelled}");

    let longest_distance_seq = get_largest_distance_seq(robo_program, &values);

    distance_travelled = get_distance_for_sequence(&longest_distance_seq, &values);
    println!(
        "The longest distance the robot can travel by rearranging the travel sequence is {distance_travelled}."
    );

    Ok(())
}
