use std::collections::HashMap;

type Grid = Vec<Vec<u64>>;

pub fn part_1(contents: &str) -> Result<u64, String> {
    let manual = parse_manual(contents)?;

    // Find the 4 lights that only have two connections - these are our corners.
    let mut corners = manual
        .iter()
        .filter(|(_, connections)| connections.len() == 2);

    // Designate an arbitrary corner as the one in the top-left.
    let (grid, _) = generate_grid(&manual, *corners.next().ok_or("No first corner")?.0);

    Ok(grid[grid.len() / 2][grid.len() / 2])
}

pub fn part_2(contents: &str) -> Result<u64, String> {
    let manual = parse_manual(contents)?;

    // Find the 4 lights that only have two connections - these are our corners.
    let corners = manual
        .iter()
        .filter(|(_, connections)| connections.len() == 2);

    // Go through the corners until we find the correct orientation.
    for (corner_light, _) in corners {
        let (_, lights_to_grid_locations) = generate_grid(&manual, *corner_light);

        let light_1 = lights_to_grid_locations[&1]; // (47, 30)
        let light_2 = lights_to_grid_locations[&2]; // (29, 59)
        let light_3 = lights_to_grid_locations[&3]; // (56, 35)

        if let Some(18) = light_1.0.checked_signed_diff(light_2.0)
            && let Some(-29) = light_1.1.checked_signed_diff(light_2.1)
            && let Some(-9) = light_1.0.checked_signed_diff(light_3.0)
            && let Some(-5) = light_1.1.checked_signed_diff(light_3.1)
            && let Some(-27) = light_2.0.checked_signed_diff(light_3.0)
            && let Some(24) = light_2.1.checked_signed_diff(light_3.1)
        {
            // Silly nonsense here to work around AoC expecting a x,y string:
            // Concat x & y together then return that as a number. Split it when putting it in as the answer.
            let light_2026 = lights_to_grid_locations[&2026];
            let x_offset = light_2026
                .0
                .checked_signed_diff(light_1.0)
                .ok_or("Overflow when computing x offset")?;
            let y_offset = light_2026
                .1
                .checked_signed_diff(light_1.1)
                .ok_or("Overflow when computing y offset")?;

            return ((x_offset + 47) * 100 + y_offset + 30)
                .try_into()
                .map_err(|err: std::num::TryFromIntError| err.to_string());
        }
    }

    Err("Could not find the correct orientation".to_string())
}

fn parse_manual(contents: &str) -> Result<HashMap<u64, Vec<u64>>, String> {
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

    Ok(manual)
}

fn generate_grid(
    manual: &HashMap<u64, Vec<u64>>,
    top_left: u64,
) -> (Grid, HashMap<u64, (usize, usize)>) {
    let mut manual = manual.clone();
    let grid_size = manual.keys().len().isqrt();
    let mut grid = (0..grid_size)
        .map(|_| (0..grid_size).map(|_| 0u64).collect::<Vec<_>>())
        .collect::<Vec<_>>();

    let mut lights_to_grid_locations = HashMap::new();

    grid[0][0] = top_left;
    lights_to_grid_locations.insert(top_left, (0, 0));

    // Moving from the corner, there should always be exactly one connection that is itself an edge.
    // Top-left -> top-right.
    for col in 0..grid_size - 1 {
        let connections = manual.get(&grid[0][col]).unwrap();
        for light in connections {
            if manual.get(light).unwrap().len() < 4 {
                grid[0][col + 1] = *light;
                lights_to_grid_locations.insert(*light, (0, col + 1));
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
                lights_to_grid_locations.insert(*light, (row + 1, 0));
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
                lights_to_grid_locations.insert(*light, (row + 1, grid_size - 1));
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
                lights_to_grid_locations.insert(*light, (grid_size - 1, col + 1));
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
            let (row, col) = lights_to_grid_locations.get(&old_edge).unwrap();
            if *row == offset - 1 {
                grid[offset][*col] = new_edge;
                lights_to_grid_locations.insert(new_edge, (offset, *col));
            } else if *row == grid_size - 1 - (offset - 1) {
                grid[grid_size - 1 - offset][*col] = new_edge;
                lights_to_grid_locations.insert(new_edge, (grid_size - 1 - offset, *col));
            } else if *col == offset - 1 {
                grid[*row][offset] = new_edge;
                lights_to_grid_locations.insert(new_edge, (*row, offset));
            } else if *col == grid_size - 1 - (offset - 1) {
                grid[*row][grid_size - 1 - offset] = new_edge;
                lights_to_grid_locations.insert(new_edge, (*row, grid_size - 1 - offset));
            } else {
                panic!(
                    "Light {new_edge} does not map to a cell on the current edge of offset {offset} (coming from {old_edge})"
                );
            }

            manual.remove(&old_edge);

            let temp = manual.clone();
            let light_connections_to_remove = temp
                .get(&new_edge)
                .unwrap()
                .iter()
                .filter(|light| lights_to_grid_locations.contains_key(light))
                .filter(|light| **light != old_edge);

            manual
                .get_mut(&new_edge)
                .unwrap()
                .retain(|light| !lights_to_grid_locations.contains_key(light));

            for connection in light_connections_to_remove {
                manual
                    .get_mut(connection)
                    .unwrap()
                    .retain(|light| *light != new_edge);
            }
        }
    }

    (grid, lights_to_grid_locations)
}

// Fancy debugging
// for row in 0..41 {
//     for col in 0..41 {
//         print!("{}", grid[row][col]);
//         if col != 41 - 1 {
//             let padding = 5 - grid[row][col].to_string().len();
//             for _ in 0..padding {
//                 print!("-");
//             }
//         }
//     }
//     println!();

//     if row != 41 - 1 {
//         for col in 0..41 {
//             print!("|");
//             if col != 41 - 1 {
//                 print!("    ");
//             }
//         }
//         println!();
//     }
// }
