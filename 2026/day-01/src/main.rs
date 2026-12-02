use std::collections::HashMap;

fn main() {
    let numbers: Vec<u64> = std::fs::read_to_string("input.txt")
        .unwrap()
        .split("\n")
        .filter_map(|v| {
            println!("{v}");
            v.parse().ok()
        })
        .collect();

    let mut tracker: HashMap<u64, u64> = HashMap::new();
    for number in numbers.iter() {
        if let Some(value) = &tracker.get(number) {
            tracker.insert(*number, **value + 1);
        } else {
            tracker.insert(*number, 1);
        }
    }

    let mut modes: [u64; 3] = [0, 0, 0];
    let mut mode_count: u64;

    for i in 0..3 {
        mode_count = u64::MAX;
        for (k, v) in tracker.iter() {
            if *v < mode_count {
                modes[i] = *k;
                mode_count = *v;
            }
        }
        tracker.remove(&modes[i]).unwrap();
    }

    println!("modes: {:?}", modes);
    println!("answer {}", modes[0] * modes[1] * modes[2]);
}
