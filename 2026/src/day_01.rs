use std::collections::HashMap;

pub fn part_1(contents: &str) -> Result<u64, String> {
    let mut vec = get_item_counts(contents)?.into_iter().collect::<Vec<_>>();
    vec.sort_by_key(|(_, id)| *id);
    vec.reverse();
    Ok(vec[0].0 * vec[1].0 * vec[2].0)
}

pub fn part_2(contents: &str) -> Result<u64, String> {
    let mut vec = get_item_counts(contents)?.into_iter().collect::<Vec<_>>();
    vec.sort_by_key(|(_, id)| *id);
    Ok(vec[0].0 * vec[1].0 * vec[2].0)
}

fn get_item_counts(contents: &str) -> Result<HashMap<u64, u64>, String> {
    let mut map = HashMap::new();
    for line in contents.lines() {
        let id = line.parse::<u64>().map_err(|err| err.to_string())?;
        map.entry(id)
            .and_modify(|count: &mut u64| *count += 1)
            .or_insert(1);
    }

    Ok(map)
}
