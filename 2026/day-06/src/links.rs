use std::collections::{HashMap, HashSet};

pub struct Links<'a> {
    inner: HashMap<&'a str, HashSet<&'a str>>,
    neighbor_limit: usize,
}

fn is_subset<T>(array: &Vec<T>, set: &HashSet<T>) -> bool
where
    T: Ord,
{
    for set_element in set.iter() {
        if array.contains(set_element) {
            continue;
        } else {
            return false;
        }
    }
    true
}

pub fn convert_links_to_grid<'a>(links: Links<'a>) -> (Vec<&'a str>, usize) {
    let corner = links.find_corner_node();
    let mut array = vec![corner];
    let next = *links.find_neighbors(corner).unwrap().iter().next().unwrap();

    let previous = corner;
    let mut previous_neighbors = links.find_neighbors(previous).unwrap();
    let mut current = next;
    let mut current_neighbors = links.find_neighbors(current).unwrap();
    let mut row_index: usize = 0;
    let mut column_count: Option<usize> = None;

    loop {
        array.push(current);

        if previous_neighbors.len() > current_neighbors.len() {
            // End of a row
            if is_subset(&array, current_neighbors) {
                // END of conversion
                break;
            }

            if row_index == 0 {
                column_count = Some(array.len());
            }

            /* Shift to next row */
            previous_neighbors = links
                .find_neighbors(array[row_index * column_count.unwrap()])
                .unwrap();
            let candidates: Vec<&str> = previous_neighbors
                .iter()
                .filter_map(|v| if array.contains(v) { None } else { Some(*v) })
                .collect();
            assert!(candidates.len() == 1);

            let previous = candidates[0];
            previous_neighbors = links.find_neighbors(previous).unwrap();

            let candidates: Vec<&str> = previous_neighbors
                .iter()
                .filter_map(|v| {
                    // Checking which neighbor has a neighbor inside of the array
                    if array.contains(v) {
                        None
                    } else if links.has_neighbor_in_array(*v, &array) {
                        Some(*v)
                    } else {
                        None
                    }
                })
                .collect();
            assert!(candidates.len() == 1);

            current = candidates[0];
            current_neighbors = links.find_neighbors(current).unwrap();

            array.push(previous);
            row_index = row_index + 1;
        } else {
            // Middle of a row aka base case
            let candidates: Vec<&str> = current_neighbors
                .iter()
                .filter_map(|v| if array.contains(v) { None } else { Some(*v) })
                .collect();
            if candidates.len() == 1 {
                // Means we are in the last row
                // walk is trivial
                previous_neighbors = current_neighbors;
                current = candidates[0];
                current_neighbors = links.find_neighbors(current).unwrap();
            } else {
                // Not in the last row, walk needs to ignore elements which are
                // BOTH not in the array and not in the row
                let previous_neighbors_not_in_array: Vec<&str> = previous_neighbors
                    .iter()
                    .filter_map(|v| if !array.contains(v) { Some(*v) } else { None })
                    .collect();
                assert!(previous_neighbors_not_in_array.len() == 1);

                let candidates: Vec<&str> = current_neighbors
                    .iter()
                    .filter_map(|v| {
                        if array.contains(v) {
                            None
                        } else if links
                            .find_neighbors(previous_neighbors_not_in_array[0])
                            .unwrap()
                            .contains(v)
                        {
                            None
                        } else {
                            Some(*v)
                        }
                    })
                    .collect();
                assert!(candidates.len() == 1);
                let previous = current;
                previous_neighbors = current_neighbors;
                current = candidates[0];
                current_neighbors = links.find_neighbors(current).unwrap();
            }
        }
    }

    (array, column_count.unwrap())
}

impl<'a> Links<'a> {
    pub fn new() -> Self {
        Self {
            inner: HashMap::new(),
            neighbor_limit: 4,
        }
    }

    pub fn find_corner_node(&self) -> &'a str {
        for (k, v) in self.inner.iter() {
            if v.len() == 2 {
                return *k;
            }
        }

        panic!("I couldn't find a corner node");
    }

    pub fn upsert_links(&mut self, node: &'a str, new_neighbors: HashSet<&'a str>) {
        /* The node is also a neighbor for each of it's neighbors */
        for new_neighbor in new_neighbors.iter() {
            if let Some(current_neighbors) = self.inner.get_mut(new_neighbor) {
                current_neighbors.insert(node);
                if current_neighbors.len() > self.neighbor_limit {
                    panic!("A node is trying to have more than 4 neighbors");
                }
            } else {
                self.inner.insert(*new_neighbor, HashSet::from([node]));
            }
        }

        if let Some(current_neighbors) = self.inner.get_mut(node) {
            for new_neighbor in new_neighbors.iter() {
                current_neighbors.insert(*new_neighbor);
            }
            if current_neighbors.len() > self.neighbor_limit {
                panic!("A node is trying to have more than 4 neighbors");
            }
        } else {
            if new_neighbors.len() > self.neighbor_limit {
                panic!("A node is trying to have more than 4 neighbors");
            }

            self.inner.insert(node, new_neighbors.clone());
        }
    }

    pub fn find_neighbors(&self, node: &'a str) -> Option<&HashSet<&'a str>> {
        self.inner.get(node)
    }

    fn has_neighbor_in_array(&self, node: &'a str, array: &Vec<&'a str>) -> bool {
        self.find_neighbors(node)
            .unwrap()
            .iter()
            .any(|v| array.contains(v))
    }
}
