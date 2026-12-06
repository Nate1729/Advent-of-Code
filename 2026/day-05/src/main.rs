use std::{collections::HashSet, hash::Hash};

mod command;
mod screen;
mod part2;
use command::Command;

fn main() {
    let argv: Vec<String> = std::env::args().collect();
    let filename = if argv.len() == 1 {
        "input.txt"
    } else {
        &argv[1]
    };
    let commands: Vec<Command> = std::fs::read_to_string(filename)
        .expect("Unable to read file")
        .trim_end()
        .split(" ")
        .map(|s| match Command::try_from(s) {
            Ok(command) => command,
            Err(e) => {
                eprintln!("{}", e);
                std::process::exit(1);
            }
        })
        .collect();

    //part1(commands);
    let total = part2::run(commands);
    println!("total = {total}");
}



fn part1(commands: Vec<Command>) {
    let mut numbers: HashSet<u16> = HashSet::new();
    let mut screen = screen::Screen::new();
    for instruction in commands.iter() {
        screen.apply_command(&instruction);
        numbers.insert(screen.show_display());
        screen.reset_display();
    }

    screen.reset_display();
    for i in 0..commands.len() {
        for j in 0..commands.len() {
            screen.apply_command(&commands[i]);
            screen.apply_command(&commands[j]);
            numbers.insert(screen.show_display());
            screen.reset_display();
        }
    }

    for i in 0..commands.len() {
        for j in 0..commands.len() {
            for k in 0..commands.len() {
                screen.apply_command(&commands[i]);
                screen.apply_command(&commands[j]);
                screen.apply_command(&commands[k]);
                numbers.insert(screen.show_display());
                screen.reset_display();
            }
        }
    }
}
