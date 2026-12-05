#[derive(Debug)]
pub struct Constraint {
    pub color: char,
    pub index: usize,
}

impl PartialEq for Constraint {
    fn eq(&self, other: &Self) -> bool {
        self.color == other.color && self.index == other.index
    }
}

fn does_length_satisfy_constraints(length: usize, constraints: &Vec<Constraint>) -> bool {
    let mut test_instructions = vec!['?'; length];
    for constraint in constraints.iter() {
        let instruction_index = constraint.index % length;
        if test_instructions[instruction_index] == '?' {
            test_instructions[instruction_index] = constraint.color;
        } else if test_instructions[instruction_index] == constraint.color {
        } else {
            // This length is not possible
            return false;
        }
    }
    true
}

pub fn calculate_moves(barcode: &Vec<char>) -> u32 {
    let constraints = generate_constraints(&barcode);
    // Just need to calculate the minimum length that doesn't have any collisions
    for length in 1..=barcode.len() {
        if does_length_satisfy_constraints(length, &constraints) {
            return length as u32;
        }
    }
    panic!("I never thought I'd get here")
}

pub fn generate_constraints(barcode: &Vec<char>) -> Vec<Constraint> {
    let mut constraints: Vec<Constraint> = Vec::new();

    for (index, color) in barcode.iter().enumerate() {
        let constraint = match *color {
            'r' => Some(Constraint { color: 'r', index }),
            'o' => Some(Constraint { color: 'o', index }),
            'y' => Some(Constraint { color: 'y', index }),
            'g' => Some(Constraint { color: 'g', index }),
            'b' => Some(Constraint { color: 'b', index }),
            'v' => Some(Constraint { color: 'v', index }),
            '?' | '\n' => None,
            c => {
                eprintln!("Unrecognized character {c}");
                None
            }
        };

        if let Some(c) = constraint {
            constraints.push(c);
        }
    }
    constraints
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_constraint_generation_simple() {
        let barcode = vec!['?', 'r', '?'];
        let answer = vec![Constraint{color:'r', index:1}];

        assert_eq!(generate_constraints(&barcode), answer);
    }

    #[test]
    fn test_no_constraints() {
        let barcode = vec!['?', '?'];
        
        assert_eq!(generate_constraints(&barcode), vec![]);
    }

    #[test]
    fn test_move_count_mono_barcode() {
        let barcode = vec!['r'];

        assert_eq!(calculate_moves(&barcode), 1);
    }

    #[test]
    fn test_move_count_repeated() {
        let barcode = vec!['r', 'r', 'r'];

        assert_eq!(calculate_moves(&barcode), 1);
    }

    #[test]
    fn test_move_count_no_repeat() {
        let barcode = vec!['r', 'o', 'y', 'g', 'v'];

        assert_eq!(calculate_moves(&barcode), 5);
    }

    #[test]
    fn test_move_count_aoc_1() {
        let barcode = vec!['r', 'g', 'b', 'r', 'g', 'b', 'r', 'g', 'b', 'r'];

        assert_eq!(calculate_moves(&barcode), 3);
    }

    #[test]
    fn test_move_count_aoc_2() {
        let barcode = vec!['?', 'r', 'v'];

        assert_eq!(calculate_moves(&barcode), 2);
    }

    #[test]
    fn test_move_count_aoc_3() {
        let barcode = vec!['o', '?', '?', 'v', '?', '?', '?', 'y'];

        assert_eq!(calculate_moves(&barcode), 5);
    }
}
