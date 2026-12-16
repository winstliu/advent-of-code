use std::collections::{HashMap, HashSet};

use z3::{Solver, ast::Int};

pub fn part_1(contents: &str) -> Result<u64, String> {
    // let manual = contents
    //     .lines()
    //     .flat_map(|line| {
    //         line.split_once('-').and_then(|(light, connections)| {
    //             Some((
    //                 light.parse::<u64>().ok()?,
    //                 connections
    //                     .split(',')
    //                     .map(|light| light.parse::<u64>())
    //                     .collect::<Result<Vec<_>, _>>()
    //                     .ok()?,
    //             ))
    //         })
    //     })
    //     .collect::<HashMap<_, _>>();

    // Normalize, such that every light is present as a key and contains all its connections.
    let mut manual: HashMap<u64, Vec<u64>> = HashMap::new();
    for line in contents.lines() {
        if let Some((light, connections)) = line.split_once('-') {
            let light = light.parse::<u64>().map_err(|err| err.to_string())?;
            let connections = connections
                .split(',')
                .map(|light| light.parse::<u64>())
                .collect::<Result<Vec<_>, _>>()
                .map_err(|err| err.to_string())?;
            for connection in connections {
                manual
                    .entry(light)
                    .and_modify(|connections| connections.push(connection))
                    .or_insert(vec![connection]);
                manual
                    .entry(connection)
                    .and_modify(|connections| connections.push(light))
                    .or_insert(vec![light]);
            }
        } else {
            return Err(format!("{line} did not contain a dash"));
        }
    }

    let grid_size = manual.keys().len().isqrt();

    let mut grid = (0..grid_size)
        .map(|_| (0..grid_size).map(|_| 0u64).collect::<Vec<_>>())
        .collect::<Vec<_>>();

    let mut light_to_grid_location = HashMap::new();

    // Find the 4 lights that only have two connections - these are our corners.
    let corners = manual
        .iter()
        .filter(|(_, connections)| connections.len() == 2)
        .collect::<Vec<_>>();

    // println!("{:?}", corners);

    // // Ditto for edges.
    // let edges = manual
    //     .iter()
    //     .filter(|(_, connections)| connections.len() == 3)
    //     .collect::<Vec<_>>();

    // println!("{:?}", edges);

    // Designate an arbitrary corner as the one in the top-left.
    grid[0][0] = *corners[0].0;
    light_to_grid_location.insert(*corners[0].0, (0, 0));

    // Moving from the corner, there should always be exactly one connection that is itself an edge.
    // Top-left -> top-right.
    for col in 0..grid_size - 1 {
        let connections = manual.get(&grid[0][col]).unwrap();
        for light in connections {
            if manual.get(light).unwrap().len() < 4 {
                grid[0][col + 1] = *light;
                light_to_grid_location.insert(*light, (0, col + 1));
                break;
            }
        }

        // Remove the connections from the manual.
        // From grid[0][col] to grid[0][col + 1].
        let light_index_to_remove = manual
            .get(&grid[0][col])
            .unwrap()
            .iter()
            .position(|light| *light == grid[0][col + 1])
            .unwrap();
        manual
            .get_mut(&grid[0][col])
            .unwrap()
            .swap_remove(light_index_to_remove);

        // From grid[0][col + 1] to grid[0][col].
        let light_index_to_remove = manual
            .get(&grid[0][col + 1])
            .unwrap()
            .iter()
            .position(|light| *light == grid[0][col])
            .unwrap();
        manual
            .get_mut(&grid[0][col + 1])
            .unwrap()
            .swap_remove(light_index_to_remove);
    }

    // Top-left -> bottom-left.
    for row in 0..grid_size - 1 {
        let connections = manual.get(&grid[row][0]).unwrap();
        for light in connections {
            if manual.get(light).unwrap().len() < 4 {
                grid[row + 1][0] = *light;
                light_to_grid_location.insert(*light, (row + 1, 0));
                break;
            }
        }

        // Remove the connections from the manual.
        // From grid[row][0] to grid[row + 1][0].
        let light_index_to_remove = manual
            .get(&grid[row][0])
            .unwrap()
            .iter()
            .position(|light| *light == grid[row + 1][0])
            .unwrap();
        manual
            .get_mut(&grid[row][0])
            .unwrap()
            .swap_remove(light_index_to_remove);

        // From grid[row + 1][0] to grid[row][0].
        let light_index_to_remove = manual
            .get(&grid[row + 1][0])
            .unwrap()
            .iter()
            .position(|light| *light == grid[row][0])
            .unwrap();
        manual
            .get_mut(&grid[row + 1][0])
            .unwrap()
            .swap_remove(light_index_to_remove);
    }

    // Top-right -> bottom-right.
    for row in 0..grid_size - 1 {
        let connections = manual.get(&grid[row][grid_size - 1]).unwrap();
        for light in connections {
            if manual.get(light).unwrap().len() < 4 {
                grid[row + 1][grid_size - 1] = *light;
                light_to_grid_location.insert(*light, (row + 1, grid_size - 1));
                break;
            }
        }

        // Remove the connections from the manual.
        // From grid[row][grid_size - 1] to grid[row + 1][grid_size - 1].
        let light_index_to_remove = manual
            .get(&grid[row][grid_size - 1])
            .unwrap()
            .iter()
            .position(|light| *light == grid[row + 1][grid_size - 1])
            .unwrap();
        manual
            .get_mut(&grid[row][grid_size - 1])
            .unwrap()
            .swap_remove(light_index_to_remove);

        // From grid[row + 1][grid_size - 1] to grid[row][grid_size - 1].
        let light_index_to_remove = manual
            .get(&grid[row + 1][grid_size - 1])
            .unwrap()
            .iter()
            .position(|light| *light == grid[row][grid_size - 1])
            .unwrap();
        manual
            .get_mut(&grid[row + 1][grid_size - 1])
            .unwrap()
            .swap_remove(light_index_to_remove);
    }

    // Bottom-left -> bottom-right.
    for col in 0..grid_size - 1 {
        let connections = manual.get(&grid[grid_size - 1][col]).unwrap();
        for light in connections {
            if manual.get(light).unwrap().len() < 4 {
                grid[grid_size - 1][col + 1] = *light;
                light_to_grid_location.insert(*light, (grid_size - 1, col + 1));
                break;
            }
        }

        // Remove the connections from the manual.
        // From grid[grid_size - 1][col] to grid[grid_size - 1][col + 1].
        let light_index_to_remove = manual
            .get(&grid[grid_size - 1][col])
            .unwrap()
            .iter()
            .position(|light| *light == grid[grid_size - 1][col + 1])
            .unwrap();
        manual
            .get_mut(&grid[grid_size - 1][col])
            .unwrap()
            .swap_remove(light_index_to_remove);

        // From grid[grid_size - 1][col + 1] to grid[grid_size - 1][col].
        let light_index_to_remove = manual
            .get(&grid[grid_size - 1][col + 1])
            .unwrap()
            .iter()
            .position(|light| *light == grid[grid_size - 1][col])
            .unwrap();
        manual
            .get_mut(&grid[grid_size - 1][col + 1])
            .unwrap()
            .swap_remove(light_index_to_remove);
    }

    for offset in 1..=grid_size / 2 {
        // At this point, we should have a bunch of lights with only one connection ((grid_size - (offset * 2)) * 4 to be exact),
        // which will form the next-inner layer.
        let old_to_new_edges = manual
            .iter()
            .filter(|(_, connections)| connections.len() == 1)
            .map(|(light, connections)| (*light, connections[0]))
            .collect::<HashMap<_, _>>();

        for (old_edge, new_edge) in old_to_new_edges {
            let (row, col) = light_to_grid_location.get(&old_edge).unwrap();
            if *row == offset - 1 {
                grid[offset][*col] = new_edge;
                light_to_grid_location.insert(new_edge, (offset, *col));
            } else if *row == grid_size - 1 - (offset - 1) {
                grid[grid_size - 1 - offset][*col] = new_edge;
                light_to_grid_location.insert(new_edge, (grid_size - 1 - offset, *col));
            } else if *col == offset - 1 {
                grid[*row][offset] = new_edge;
                light_to_grid_location.insert(new_edge, (*row, offset));
            } else if *col == grid_size - 1 - (offset - 1) {
                grid[*row][grid_size - 1 - offset] = new_edge;
                light_to_grid_location.insert(new_edge, (*row, grid_size - 1 - offset));
            } else {
                panic!("Oops");
            }

            manual.remove(&old_edge);

            let temp = manual.clone();
            let light_connections_to_remove = temp
                .get(&new_edge)
                .unwrap()
                .iter()
                .filter(|light| light_to_grid_location.contains_key(light))
                .filter(|light| **light != old_edge);

            manual
                .get_mut(&new_edge)
                .unwrap()
                .retain(|light| !light_to_grid_location.contains_key(light));

            for connection in light_connections_to_remove {
                manual
                    .get_mut(connection)
                    .unwrap()
                    .retain(|light| *light != new_edge);
            }
        }
    }

    Ok(grid[grid_size / 2][grid_size / 2])
}

pub fn part_2(contents: &str) -> Result<u64, String> {
    Ok(0)
}
