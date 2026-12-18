use std::collections::{HashMap, HashSet};
mod links;

fn find_corner_node<'a>(node_to_neighbors: &'a HashMap<&str, HashSet<&str>>) -> &'a str {
    for (k, v) in node_to_neighbors.iter() {
        if v.len() == 2 {
            return *k;
        }
    }
    panic!("I couldn't find a corner node");
}

fn find_coordinates_of_element<T>(array: &Vec<T>, element: T) -> Option<usize>
where
    T: Ord,
{
    for (i, array_element) in array.iter().enumerate() {
        if *array_element == element {
            return Some(i);
        }
    }

    None
}

fn safe_diff(a: usize, b: usize) -> usize {
    if a > b { a - b } else { b - a }
}

fn main() {
    // The numbers are just ids, do not need to convert them
    let lines = std::fs::read_to_string("input.txt").expect("Couldn't read file");

    let mut graph = links::Links::new();
    for raw_line in lines.lines() {
        let line = raw_line.trim_end();
        let (node, neighbors): (&str, HashSet<&str>) =
            if let Some((node, rest)) = line.split_once("-") {
                let neighbors: HashSet<_> = rest.split(",").collect();
                (node, neighbors)
            } else {
                panic!("Couldn't parse line, missing -");
            };
        graph.upsert_links(node, neighbors);
    }

    let (array, side_length) = links::convert_links_to_grid(graph);
    let index_1 = find_coordinates_of_element(&array, "1").unwrap();
    let index_2 = find_coordinates_of_element(&array, "2").unwrap();
    let index_2026 = find_coordinates_of_element(&array, "2026").unwrap();
    println!("side length {side_length}");
    println!("Array length is {}", array.len());

    let mut coordinates = vec![
        (index_1 / side_length, index_1 % side_length),
        (index_2 / side_length, index_2 % side_length),
        (index_2026 / side_length, index_2026 % side_length),
    ];

    let proper_coordinates: Vec<(usize, usize)> = vec![(47, 30), (29, 59), (56, 35)];

    match safe_diff(coordinates[0].0, coordinates[1].0) {
        18 => (),
        19 => {
            let mut temp = coordinates[0].0;
            coordinates[0].0 = coordinates[0].1;
            coordinates[0].1 = temp;

            temp = coordinates[1].0;
            coordinates[1].0 = coordinates[1].1;
            coordinates[1].1 = temp;

            temp = coordinates[2].0;
            coordinates[2].0 = coordinates[2].1;
            coordinates[2].1 = temp;
        }
        _ => panic!("This should never happen"),
    };

    if coordinates[0].0 < coordinates[1].0 {
        // Reverse row index
        coordinates[0].0 = side_length - coordinates[0].0;
        coordinates[1].0 = side_length - coordinates[1].0;
        coordinates[2].0 = side_length - coordinates[2].0;
    }

    if coordinates[0].1 > coordinates[1].1 {
        // Reverse column index
        coordinates[0].1 = side_length - coordinates[0].1;
        coordinates[1].1 = side_length - coordinates[1].1;
        coordinates[2].1 = side_length - coordinates[2].1;
    }

    for ords in coordinates {
        println!("({}, {})", ords.0, ords.1);
    }
}

#[allow(unused)]
fn part1(node_to_neighbors: HashMap<&str, HashSet<&str>>) {
    let mut diagonal: Vec<&str> = vec![];

    /* Now we can walk the diagonal */
    let mut corner = find_corner_node(&node_to_neighbors);
    //println!("{} is an id of a corner node", corner);

    loop {
        //println!("Starting from corner: {}", corner);
        let neighbors = node_to_neighbors.get(corner).unwrap();
        let neighbors: Vec<&str> = if let Some(previous_corner) = diagonal.last() {
            neighbors
                .difference(node_to_neighbors.get(*previous_corner).unwrap())
                .map(|v| *v)
                .collect()
        } else {
            neighbors.iter().map(|v| *v).collect()
        };
        //println!("Corner {} has neighbors: {:?}", corner, neighbors);

        let cousin_1 = node_to_neighbors.get(&neighbors[0]).unwrap();
        let cousin_2 = node_to_neighbors.get(&neighbors[1]).unwrap();

        let related: Vec<&str> = cousin_1
            .intersection(&cousin_2)
            .filter(|value| **value != corner)
            .map(|v| *v)
            .collect();
        diagonal.push(corner);
        corner = related[0];
        //println!("Checking if {} is the end", corner);

        if node_to_neighbors.get(corner).unwrap().len() == 2 {
            diagonal.push(corner);
            break;
        }
    }

    println!("{:?}", diagonal);
    println!("center point is {}", diagonal[diagonal.len() / 2]);
}
