use std::collections::{HashMap, VecDeque};

use aoc::{
    common::{self, HashMapVector},
    io,
};

fn solve<const PART: usize>(input: &str) -> String {
    let mut connections: HashMap<usize, Vec<usize>> = HashMap::new();
    for line in input.split("\n") {
        if line.is_empty() {
            continue;
        }
        let ids = io::tokenize(line, "-");

        //println!("[{}---{}]", ids[0], ids[1]);
        let other_id: Vec<usize> = io::tokenize(ids[1], ",")
            .iter()
            .map(|s| io::parse_num(s))
            .collect();
        let id = io::parse_num(ids[0]);
        for other in other_id.iter() {
            connections.add_to_vector_hashmap(other, id);
            connections.add_to_vector_hashmap(&id, *other);
        }
    }

    if PART == 1 {
        let mut queue = VecDeque::new();
        let vertices: Vec<usize> = connections
            .iter()
            .filter(|x| x.1.len() == 2)
            .map(|x| *x.0)
            .collect();

        for v in vertices {
            queue.push_back((v, 0));
        }

        let mut distance_map: HashMap<usize, usize> = HashMap::new();
        while let Some((idx, distance)) = queue.pop_front() {
            if distance_map.get(&idx).is_none() {
                distance_map.insert(idx, distance);
                for idx in connections.get(&idx).unwrap() {
                    queue.push_back((*idx, distance + 1));
                }
            }
        }

        let max_distance_idx = distance_map.iter().max_by_key(|x| x.1).unwrap();

        max_distance_idx.0.to_string()
    } else {
        let mut queue = VecDeque::new();
        queue.push_back((1, 1, 0));
        queue.push_back((2, 2, 0));
        queue.push_back((3, 3, 0));
        queue.push_back((2026, 2026, 0));

        let mut distance_map = HashMap::new();

        while let Some((idx, from, distance)) = queue.pop_front() {
            if distance_map.contains_key(&(idx, from)) {
                continue;
            }
            distance_map.insert((idx, from), distance);

            for other_idx in connections.get(&idx).unwrap() {
                queue.push_back((*other_idx, from, distance + 1));
            }
        }

        let coordinates = [(47, 30), (29, 59), (56, 35)];

        let mut possibility_map = HashMap::new();
        let mut coordinate_queue = VecDeque::new();

        for (i, coordinate) in coordinates.iter().enumerate() {
            coordinate_queue.push_back((i + 1, *coordinate));
        }

        while let Some((idx, coords)) = coordinate_queue.pop_front() {
            if possibility_map.contains_key(&coords) {
                continue;
            }

            //println!("{},{} => {}", coords.0, coords.1, idx);

            possibility_map.insert(coords, vec![idx]);
            let neighbors = connections.get(&idx).unwrap();
            for n in neighbors {
                let mut cnt = 0;
                for i in 0..3 {
                    let d = *distance_map.get(&(*n, i + 1)).unwrap();
                    if (coords.0 as i32 - coordinates[i].0 as i32 + 1i32).abs()
                        + (coords.1 as i32 - coordinates[i].1 as i32).abs()
                        == d
                    {
                        cnt += 1;
                    }
                }
                if cnt == 3 {
                    coordinate_queue.push_back((*n, (coords.0 + 1, coords.1)));
                }
                cnt = 0;
                for i in 0..3 {
                    let d = *distance_map.get(&(*n, i + 1)).unwrap();
                    if (coords.0 as i32 - coordinates[i].0 as i32 - 1i32).abs()
                        + (coords.1 as i32 - coordinates[i].1 as i32).abs()
                        == d
                    {
                        cnt += 1;
                    }
                }
                if cnt == 3 {
                    coordinate_queue.push_back((*n, (coords.0 - 1, coords.1)));
                }
                cnt = 0;
                for i in 0..3 {
                    let d = *distance_map.get(&(*n, i + 1)).unwrap();
                    if (coords.0 as i32 - coordinates[i].0 as i32).abs()
                        + (coords.1 as i32 - coordinates[i].1 as i32 + 1i32).abs()
                        == d
                    {
                        cnt += 1;
                    }
                }
                if cnt == 3 {
                    coordinate_queue.push_back((*n, (coords.0, coords.1 + 1)));
                }
                cnt = 0;
                for i in 0..3 {
                    let d = *distance_map.get(&(*n, i + 1)).unwrap();
                    if (coords.0 as i32 - coordinates[i].0 as i32).abs()
                        + (coords.1 as i32 - coordinates[i].1 as i32 - 1i32).abs()
                        == d
                    {
                        cnt += 1;
                    }
                }
                if cnt == 3 {
                    coordinate_queue.push_back((*n, (coords.0, coords.1 - 1)));
                }
            }
        }

        let mut idx_to_possible_coords_map = HashMap::new();

        for (k, v) in possibility_map.iter() {
            for idx in v {
                idx_to_possible_coords_map.add_to_vector_hashmap(idx, k);
            }
        }

        let mut ret = (0, 0);
        for possible_ans in idx_to_possible_coords_map.get(&2026).unwrap() {
            let mut cnt = 0;
            let mut total = 0;
            for (other_idx, v) in idx_to_possible_coords_map.iter() {
                if v.len() == 1 {
                    total += 1;
                    let d = *distance_map.get(&(*other_idx, 2026)).unwrap();
                    if (possible_ans.0 as i32 - v[0].0).abs()
                        + (possible_ans.1 as i32 - v[0].1).abs()
                        == d
                    {
                        cnt += 1;
                    }
                }
            }
            if cnt == total {
                ret = **possible_ans;
            }
        }

        format!("{},{}", ret.0, ret.1).to_string()
    }
}

fn main() {
    if let Some(input) = common::get_input() {
        common::timed(&input, solve::<1>, true);
        common::timed(&input, solve::<2>, false);
    }
}
