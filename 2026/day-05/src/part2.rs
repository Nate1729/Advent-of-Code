use std::collections::{HashSet, VecDeque};
use crate::command::Command;
use crate::screen::Screen;

pub fn run(commands: Vec<Command>) -> u64 {
    let mut found_numbers: HashSet<u16> = HashSet::from([0]);
    let mut queue: VecDeque<u16> = VecDeque::from([0]);
    let mut screen = Screen::new_with_custom_limit(9999);


    while let Some(number) = queue.pop_front() {
        for command in &commands {
            screen.update_display(number);
            screen.apply_command(command);
            let next = screen.show_display();

            if found_numbers.insert(next) {
                queue.push_back(next);
            }
        }
    }

    found_numbers.iter().fold(0, |acc, item| {
        acc + (*item as u64)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_single_append() {
        // Arrange
        let commands = vec![Command::Append(9)];

        // Act
        let total = run(commands);

        // Assert
        assert_eq!(total, 9+99+999+9999);
    }

    #[test]
    fn test_single_multiply() {
        // Arrange
        let commands = vec![Command::Multiply(9)];

        // Act
        let total = run(commands);

        // Assert
        assert_eq!(total, 0);
    }

}
