use std::collections::HashSet;

fn part1() {
    let waypoints = vec!['r', 'o', 'y', 'g', 'b', 'v'];
    let program: Vec<char> = std::fs::read_to_string("input.txt")
        .expect("Couldn't read files")
        .chars()
        .collect();

    let mut total: u64 = 0;
    let mut w_iter = waypoints.iter().cycle();
    w_iter.next();

    for c in program.iter() {
        let mut counter: u64 = 0;
        if *c == '\n' {
            continue;
        }

        loop {
            counter += 1;
            if let Some(value) = w_iter.next() {
                if *value == *c {
                    total += counter;
                    break;
                }
            } else {
                panic!("Couldn't find a match");
            }
        }
    }

    println!("Total moves {total}")
}

fn find_next_waypoint(current_waypoint: usize, rest: &mut HashSet<usize>) -> usize {
    let mut distance: usize = 0;
    let mut next_waypoint: usize = current_waypoint;
    for waypoint in rest.iter() {
        let d = next_occurance(current_waypoint, *waypoint, 6);
        if d > distance {
            distance = d;
            next_waypoint = *waypoint;
        }
    }
    rest.remove(&next_waypoint);
    next_waypoint
}

fn next_occurance(start: usize, end: usize, n: usize) -> usize {
    
    let diff = if end > start {
        end - start
    } else if start == end {
        n
    } else {
        end + 6 - start
    };
    println!("{start} to {end} is {diff} moves");
    diff
}

fn part2() {
    let program: Vec<char> = std::fs::read_to_string("input.txt")
        .expect("Couldn't read files")
        .chars()
        .filter_map(|value| if value == '\n' { None } else { Some(value) })
        .collect();

    let mut totals: [u32; 6] = [0; 6];

    for c in program.iter() {
        match *c {
            'r' => totals[0] += 1,
            'o' => totals[1] += 1,
            'y' => totals[2] += 1,
            'g' => totals[3] += 1,
            'b' => totals[4] += 1,
            'v' => totals[5] += 1,
            _ => panic!("Unknown character"),
        };
    }
    dbg!(totals);

    let mut available_waypoints: HashSet<usize> = HashSet::from([1, 2, 3, 4, 5]);
    let mut current_waypoint = 0;
    let mut move_count = 0;

    /* Red is a special case because we start there */
    move_count += totals[0] * 6;

    while available_waypoints.len() > 0 {
        dbg!(current_waypoint);
        dbg!(move_count);
        let next_waypoint = find_next_waypoint(current_waypoint, &mut available_waypoints);
        if totals[next_waypoint] > 0 {
            move_count +=
                next_occurance(current_waypoint, next_waypoint, 6) as u32 + 6 * (totals[next_waypoint] - 1);
            current_waypoint = next_waypoint;
        }
    }

    println!("total moves: {}", move_count);
}

fn main() {
    part2();
}
