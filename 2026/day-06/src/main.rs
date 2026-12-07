use std::collections::{HashMap, HashSet};

fn find_corner_node<'a>(node_to_neighbors: &'a HashMap<&str, HashSet<&str>>) -> &'a str {
    for (k, v) in node_to_neighbors.iter() {
        if v.len() == 2 {
            return *k;
        }
    }
    panic!("I couldn't find a corner node");
}

fn main() {
    // The numbers are just ids, do not need to convert them
    let mut node_to_neighbors: HashMap<&str, HashSet<&str>> = HashMap::new();
    let lines = std::fs::read_to_string("input.txt").expect("Couldn't read file");

    for raw_line in lines.lines() {
        let line = raw_line.trim_end();
        let (node, neighbors): (&str, HashSet<&str>) =
            if let Some((node, rest)) = line.split_once("-") {
                let neighbors: HashSet<_> = rest.split(",").collect();
                if neighbors.len() > 4 {
                    panic!("It shouldn't be possible to have more than 4 neighbors to a node");
                }
                assert!(neighbors.len() <= 4);
                (node, neighbors)
            } else {
                panic!("Couldn't parse line, missing -");
            };

        /* Step 1: update node */
        if let Some(previous_neighbors) = node_to_neighbors.get_mut(node) {
            // The node already exists, we should merge neighbors
            for neighbor in neighbors.clone() {
                previous_neighbors.insert(neighbor);
            }
            assert!(previous_neighbors.len() <= 4);
        } else {
            // New Node we can add it
            let is_new = node_to_neighbors
                .insert(node, neighbors.clone())
                .is_none();
            assert!(is_new);
        }

        /* Now for each of the neighbors, we have to add node */
        for neighbor in neighbors {
            if let Some(previous_neighbors) = node_to_neighbors.get_mut(&neighbor) {
                // Node already exists, we merge node in
                previous_neighbors.insert(node);
            } else {
                // Node doesn't exist, so we add it
                let is_new = node_to_neighbors
                    .insert(neighbor, HashSet::from([node]))
                    .is_none();
                assert!(is_new);
            }
        }
    }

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
    println!("center point is {}", diagonal[diagonal.len()/2]);
}
