use std::collections::HashMap;
use std::str::FromStr;

use anyhow::{Context, Error, Result};

struct ContainerIds(Vec<u64>);

impl ContainerIds {
    /// Returns the product of the three most and least common container IDs.
    fn three_most_and_least_common_ids_product(&self) -> (u64, u64) {
        let mut counter: HashMap<u64, u64> = HashMap::new();

        for id in &self.0 {
            *counter.entry(*id).or_insert(0) += 1;
        }

        let mut items = counter.into_iter().collect::<Vec<_>>();
        items.sort_unstable_by_key(|(_, count)| *count);

        (
            items.iter().rev().take(3).map(|(id, _)| *id).product(),
            items.iter().take(3).map(|(id, _)| *id).product(),
        )

        // Another way to implement this without allocating and sorting is to iterate through the
        // counter and keep track of the three most and least common ids.
        //
        // let mut items = counter.into_iter();
        //
        // let mut most_common_ids: [(u64, u64); 3] =
        //     std::array::from_fn(|_| items.next().expect("at least 3 unique container ids"));
        // let mut least_common_ids = most_common_ids;
        //
        // for item in items {
        //     let (index, min_item) = most_common_ids
        //         .iter()
        //         .enumerate()
        //         .min_by_key(|(_, (_, count))| *count)
        //         .expect("at least 3 unique container ids");
        //
        //     if item.1 > min_item.1 {
        //         most_common_ids[index] = item;
        //     }
        //
        //     let (index, max_item) = least_common_ids
        //         .iter()
        //         .enumerate()
        //         .max_by_key(|(_, (_, count))| *count)
        //         .expect("at least 3 unique container ids");
        //
        //     if item.1 < max_item.1 {
        //         least_common_ids[index] = item;
        //     }
        // }
        //
        // (
        //     most_common_ids.map(|(id, _)| id).iter().product(),
        //     least_common_ids.map(|(id, _)| id).iter().product(),
        // )
    }
}

impl FromStr for ContainerIds {
    type Err = Error;

    fn from_str(s: &str) -> Result<ContainerIds, Error> {
        Ok(ContainerIds(
            s.lines()
                .map(|line| {
                    line.parse::<u64>()
                        .with_context(|| format!("invalid container ID: {line}"))
                })
                .collect::<Result<Vec<u64>, Error>>()?,
        ))
    }
}

pub fn solve(input: &str) -> Result<()> {
    let container_ids = ContainerIds::from_str(input)?;
    let (most, least) = container_ids.three_most_and_least_common_ids_product();

    println!("Part 1: {most}");
    println!("Part 2: {least}");

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE_INPUT: &str = "\
57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76
";

    #[test]
    fn sample() {
        let container_ids = ContainerIds::from_str(SAMPLE_INPUT).unwrap();
        let (most, least) = container_ids.three_most_and_least_common_ids_product();
        assert_eq!(most, 186_276);
        assert_eq!(least, 193_050);
    }
}
