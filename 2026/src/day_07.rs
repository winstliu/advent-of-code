use std::{
    collections::{HashMap, HashSet},
    num::ParseIntError,
};

#[derive(Clone, Copy, Debug)]
enum Position<'a> {
    // x, y
    Exact(u64, u64),
    // x_offset, y_offset, from
    AbsoluteOffset(i64, i64, &'a str),
    // closer, further
    RelativeOffset(&'a str, &'a str),
    // a, b
    Between(&'a str, &'a str),
}

pub fn part_1(contents: &str) -> Result<u64, String> {
    let locations = parse_locations(contents)?;

    let mut cache = HashMap::new();
    let (x, y) = get_coords("SHOVEL", &locations, &mut cache, &mut HashSet::new(), 0)
        .ok_or("No solution")?;

    println!("{x},{y}");
    Ok(0)
}

pub fn part_2(contents: &str) -> Result<u64, String> {
    let locations = parse_locations(contents)?;

    let mut cache = HashMap::new();
    let (x, y) =
        get_coords("X", &locations, &mut cache, &mut HashSet::new(), 0).ok_or("No solution")?;

    println!("{x},{y}");
    Ok(0)
}

fn parse_locations(contents: &str) -> Result<HashMap<&str, Vec<Position<'_>>>, String> {
    let mut locations = HashMap::new();

    for line in contents.lines() {
        let (location, rest) = line
            .split_once(" is ")
            .ok_or("Could not determine location")?;

        if let Some(coords) = rest.strip_prefix("at ") {
            let (x, y) = coords
                .split_once(',')
                .ok_or("Could not determine location")?;

            let position = Position::Exact(
                x.parse().map_err(|err: ParseIntError| err.to_string())?,
                y.parse().map_err(|err: ParseIntError| err.to_string())?,
            );
            locations
                .entry(location)
                .and_modify(|positions: &mut Vec<Position<'_>>| positions.push(position))
                .or_insert(vec![position]);
        } else if let Some(locs) = rest.strip_prefix("between ") {
            let (a, c) = locs
                .split_once(" and ")
                .ok_or("Could not determine location")?;

            let position = Position::Between(a, c);
            locations
                .entry(location)
                .and_modify(|positions| positions.push(position))
                .or_insert(vec![position]);

            // If location is in between A & C (for example, A ----- location ----- C), then:
            // C = location + (location - A) = 2B - A
            // A = location - (C - location) = 2B - C
            let position = Position::RelativeOffset(location, c);
            locations
                .entry(a)
                .and_modify(|positions| positions.push(position))
                .or_insert(vec![position]);

            let position = Position::RelativeOffset(location, a);
            locations
                .entry(c)
                .and_modify(|positions| positions.push(position))
                .or_insert(vec![position]);
        } else {
            let (coords, from) = rest
                .split_once(" from ")
                .ok_or("Could not determine location")?;
            let (x_offset, y_offset) = coords
                .split_once(',')
                .ok_or("Could not determine location")?;

            let x_offset = x_offset
                .parse()
                .map_err(|err: ParseIntError| err.to_string())?;
            let y_offset = y_offset
                .parse()
                .map_err(|err: ParseIntError| err.to_string())?;

            let position = Position::AbsoluteOffset(x_offset, y_offset, from);
            locations
                .entry(location)
                .and_modify(|positions| positions.push(position))
                .or_insert(vec![position]);

            // Now do the opposite as well.
            let flipped_position = Position::AbsoluteOffset(-x_offset, -y_offset, location);
            locations
                .entry(from)
                .and_modify(|positions| positions.push(flipped_position))
                .or_insert(vec![flipped_position]);
        }
    }

    Ok(locations)
}

fn get_coords<'a>(
    location: &'a str,
    locations: &HashMap<&str, Vec<Position<'a>>>,
    cache: &mut HashMap<&'a str, (u64, u64)>,
    seen_locations: &mut HashSet<&'a str>,
    depth: usize,
) -> Option<(u64, u64)> {
    seen_locations.insert(location);
    let indent = "  ".repeat(depth);
    println!(
        "{indent}{location}: {:?}, excluding: {:?}",
        locations.get(location),
        seen_locations
    );
    let positions = match cache.get(location) {
        Some((x, y)) => vec![Position::Exact(*x, *y)],
        None => locations
            .get(location)?
            .to_owned()
            .into_iter()
            .filter(|position| match position {
                Position::AbsoluteOffset(_, _, from) => !seen_locations.contains(from) && !cache.contains_key(from),
                Position::RelativeOffset(closer, further) => !seen_locations.contains(closer) && !cache.contains_key(closer) && !seen_locations.contains(further) && !cache.contains_key(further),
                _ => true,
            })
            .collect(),
    };

    for position in positions {
        println!("{indent}  Investigating {:?}", position);
        match position {
            Position::Exact(x, y) => return Some((x, y)),
            Position::AbsoluteOffset(x_offset, y_offset, from) => {
                if let Some((x, y)) = get_coords(from, locations, cache, seen_locations, depth + 1)
                {
                    let coords = (x.strict_add_signed(x_offset), y.strict_add_signed(y_offset));
                    cache.insert(location, coords);
                    return Some(coords);
                }
                println!("{indent}  BACKTRACK");
            }
            Position::RelativeOffset(closer, further) => {
                if let Some((x_closer, y_closer)) =
                    get_coords(closer, locations, cache, seen_locations, depth + 1)
                    && let Some((x_further, y_further)) =
                        get_coords(further, locations, cache, seen_locations, depth + 1)
                {
                    let x_offset = x_further.checked_signed_diff(x_closer).unwrap();
                    let y_offset = y_further.checked_signed_diff(y_closer).unwrap();
                    return Some((x_closer.strict_add_signed(x_offset), y_closer.strict_add_signed(y_offset)))
                }
                println!("{indent}  BACKTRACK");
            }
            Position::Between(a, b) => {
                if let Some((x1, y1)) = get_coords(a, locations, cache, seen_locations, depth + 1)
                    && let Some((x2, y2)) =
                        get_coords(b, locations, cache, seen_locations, depth + 1)
                {
                    let coords = ((x1 + x2) / 2, (y1 + y2) / 2);
                    cache.insert(location, coords);
                    return Some(coords);
                }
                println!("{indent}  BACKTRACK");
            }
        }
    }

    // println!("{:?}", cache);

    None
}
