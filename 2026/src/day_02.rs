use std::collections::HashMap;

#[repr(u8)]
#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Hash)]
enum Waypoint {
    Red = 0,
    Orange = 1,
    Yellow = 2,
    Green = 3,
    Blue = 4,
    Violet = 5,
}

impl Waypoint {
    fn distance(&self, to: &Waypoint) -> u8 {
        let from = *self as u8;
        let to = *to as u8;

        if to > from { to - from } else { to + 6 - from }
    }
}

impl TryFrom<char> for Waypoint {
    type Error = String;
    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            'r' => Ok(Waypoint::Red),
            'o' => Ok(Waypoint::Orange),
            'y' => Ok(Waypoint::Yellow),
            'g' => Ok(Waypoint::Green),
            'b' => Ok(Waypoint::Blue),
            'v' => Ok(Waypoint::Violet),
            _ => Err(format!("Unexpected value {value}")),
        }
    }
}

pub fn part_1(contents: &str) -> Result<u64, String> {
    Ok(contents
        .trim()
        .chars()
        .map(|c| c.try_into())
        .try_fold((Waypoint::Red, 0u64), |(from, total), to| {
            let to = to?;
            let distance: u64 = from.distance(&to).into();
            Ok::<(Waypoint, u64), String>((to, total + distance))
        })?
        .1)
}

pub fn part_2(contents: &str) -> Result<u64, String> {
    let mut waypoints = HashMap::new();
    contents
        .trim()
        .chars()
        .map::<Result<Waypoint, _>, _>(|c| c.try_into())
        .try_for_each(|waypoint| {
            waypoints
                .entry(waypoint?)
                .and_modify(|count: &mut u64| *count += 1)
                .or_insert(1);

            Ok::<_, String>(())
        })?;

    let mut total_distance = 0;
    let mut current_waypoint = Waypoint::Red;
    let best_waypoint_order = vec![
        Waypoint::Red,
        Waypoint::Violet,
        Waypoint::Blue,
        Waypoint::Green,
        Waypoint::Yellow,
        Waypoint::Orange,
    ];
    for best_waypoint in best_waypoint_order {
        while let Some(count) = waypoints.get_mut(&best_waypoint)
            && *count > 0
        {
            let distance: u64 = current_waypoint.distance(&best_waypoint).into();
            total_distance += distance;
            current_waypoint = best_waypoint;
            *count -= 1;
        }
    }

    Ok(total_distance)
}
