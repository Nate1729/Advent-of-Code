mod part1;

use part1::calculate_moves;

fn main() {
    let argv: Vec<String> = std::env::args().collect();
    let file_name = if argv.len() == 1 {
        println!("no file provided, defaulting to input.txt");
        "input.txt"
    } else {
        &argv[1]
    };

    /* Part 1
    let total: u32 = std::fs::read_to_string(file_name)
        .expect("couldn't read_file")
        .lines()
        .fold(0, |acc, line| {
            let barcode: Vec<char> = line.chars().collect();

            acc + calculate_moves(&barcode)
        });
    println!("total moves: {}", total);
    */

    let foo: Vec<char> = std::fs::read_to_string(file_name).expect("Couldn't read file").chars().filter_map(|element| {
        if element == '\n' {
            None
        } else {
            Some(element)
        }
    }).collect();
    let total = calculate_moves(&foo);
    println!("The part2 total is {}", total);
}
