use std::fs;

struct Location {
    row: usize,
    column: usize,
}

impl std::fmt::Display for Location {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "({}, {})", self.row, self.column)
    }
}

impl PartialEq for Location {
    fn eq(&self, other: &Self) -> bool {
        self.row == other.row && self.column == other.column
    }
}

fn read_tree_locations_from_file(filename: &str) -> Vec<Location> {
    let mut row: usize = 0;
    let mut column: usize = 0;
    let mut tree_locations: Vec<Location> = Vec::new();
    for datum in fs::read_to_string(filename)
        .expect("Couldn't read input file")
        .chars()
        .into_iter()
    {
        match datum {
            '#' => {
                tree_locations.push(Location { row, column });
                column += 1;
            }
            '.' => column += 1,
            '\n' => {
                row += 1;
                column = 0;
                continue;
            }
            _ => {
                eprintln!("{} is an unrecognized character", datum);
            }
        };
    }
    tree_locations
}

fn find_squares_at_location(locations: &Vec<Location>, index: usize) -> usize {
    let root = &locations[index];
    let mut count: usize = 0;
    for i in index + 1..locations.len() {
        if locations[i].row > root.row {
            // Can't be a top-right corner
            if locations[i].column >= root.column {
                continue;
            }

            // At this point we are testing a rotated square with
            // `locations[i]` being the modified bottom left corner

            // taxi cab metric
            let rotation = root.column - locations[i].column;
            let offset = locations[i].row - root.row;

            let top_right = Location {
                row: root.row + rotation,
                column: root.column + offset,
            };
            let bottom_right = Location {
                column: top_right.column - rotation,
                row: top_right.row + offset,
            };

            if locations.contains(&top_right) && locations.contains(&bottom_right) {
                count += 1;
            }
        } else if locations[i].row < root.row {
            panic!("Locations is not sorted");
        } else {
            let diff = locations[i].column - root.column;

            let bottom_left = Location {
                row: root.row + diff,
                column: root.column,
            };
            let bottom_right = Location {
                row: root.row + diff,
                column: root.column + diff,
            };

            if locations.contains(&bottom_left) && locations.contains(&bottom_right) {
                count += 1;
            }
        }
    }
    count
}

fn main() {
    let argv: Vec<String> = std::env::args().collect();
    let input_file: &str = if argv.len() == 1 {
        println!("No input file provided, defaulting to input.txt");
        "input.txt"
    } else {
        &argv[1]
    };

    let tree_locations = read_tree_locations_from_file(input_file);

    let mut square_tree_count = 0;

    for (index, location) in tree_locations.iter().enumerate() {
        if index == tree_locations.len() - 3 {
            // Not enough points left to check
            break;
        }

        square_tree_count += find_squares_at_location(&tree_locations, index);
    }

    println!("There are {} trees", tree_locations.len());
    println!("Thre are {} normal tree squares", square_tree_count);
}
