use std::collections::{hash_map::Entry, HashMap, VecDeque};

use aoc::{
    common::{self, HashMapVector},
    io,
};

fn l1_distance(c1: &(i32, i32), c2: &(i32, i32)) -> i32 {
    (c1.0 - c2.0).abs() + (c1.1 - c2.1).abs()
}

const NEWS: [(i32, i32); 4] = [(0, 1), (1, 0), (-1, 0), (0, -1)];

fn solve<const PART: usize>(
    input: &str,
    part2_id: Option<usize>,
    part2_fixed_points: Option<[(usize, (i32, i32)); 3]>,
) -> String {
    let mut connections: HashMap<usize, Vec<usize>> = HashMap::new();
    for line in input.split("\n") {
        if line.is_empty() {
            continue;
        }
        let ids = io::tokenize(line, "-");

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
        let corner_vertices: Vec<usize> = connections
            .iter()
            .filter(|x| x.1.len() == 2)
            .map(|x| *x.0)
            .collect();

        for v in corner_vertices {
            queue.push_back((v, 0));
        }

        let mut distance_map: HashMap<usize, usize> = HashMap::new();
        while let Some((idx, distance)) = queue.pop_front() {
            if let Entry::Vacant(e) = distance_map.entry(idx) {
                e.insert(distance);
                for idx in connections.get(&idx).unwrap() {
                    queue.push_back((*idx, distance + 1));
                }
            }
        }

        // Midpoint of the grid is the farthest point from all corner vertices
        distance_map
            .iter()
            .max_by_key(|x| x.1)
            .unwrap()
            .0
            .to_string()
    } else {
        let part2_id = part2_id.unwrap();
        let fixed_points = part2_fixed_points.unwrap();

        let mut queue = VecDeque::new();
        queue.push_back((1, 1, 0));
        queue.push_back((2, 2, 0));
        queue.push_back((3, 3, 0));
        queue.push_back((part2_id, part2_id, 0));

        let mut distance_map: HashMap<(usize, usize), i32> = HashMap::new();

        while let Some((idx, from, distance)) = queue.pop_front() {
            if distance_map.contains_key(&(idx, from)) {
                continue;
            }
            distance_map.insert((idx, from), distance);

            for other_idx in connections.get(&idx).unwrap() {
                queue.push_back((*other_idx, from, distance + 1));
            }
        }

        let mut possibility_map = HashMap::new();
        let mut coordinate_queue = VecDeque::new();

        for (id, coordinate) in fixed_points.iter() {
            coordinate_queue.push_back((*id, *coordinate));
        }

        while let Some((idx, coords)) = coordinate_queue.pop_front() {
            if possibility_map.contains_key(&coords) {
                continue;
            }

            possibility_map.insert(coords, vec![idx]);

            let neighbors = connections.get(&idx).unwrap();
            for n in neighbors {
                for (dx, dy) in NEWS.iter() {
                    let cx = coords.0 + dx;
                    let cy = coords.1 + dy;
                    let mut cnt = 0;
                    for (id, fp) in fixed_points.iter() {
                        let d = *distance_map.get(&(*n, *id)).unwrap();
                        if l1_distance(&(cx, cy), fp) == d {
                            cnt += 1;
                        }
                    }
                    if cnt == 3 {
                        coordinate_queue.push_back((*n, (cx, cy)));
                    }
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
        for possible_ans in idx_to_possible_coords_map.get(&part2_id).unwrap() {
            let mut cnt = 0;
            let mut total = 0;
            for (other_idx, v) in idx_to_possible_coords_map.iter() {
                // Check for the ID point against all other FIXED POINTS apart from 1, 2 and 3. Since these 3 are not enough to uniquely determine the position of the ID point
                if v.len() == 1 {
                    total += 1;
                    let d = *distance_map.get(&(*other_idx, part2_id)).unwrap();
                    if l1_distance(possible_ans, v[0]) == d {
                        cnt += 1;
                    }
                }
            }
            // Pick the candidate which has the most (=all) votes
            if cnt == total {
                ret = **possible_ans;
            }
        }

        format!("{},{}", ret.0, ret.1).to_string()
    }
}

fn main() {
    if let Some(input) = common::get_input() {
        aoc::timed!(1, solve::<1>, &input, None, None);

        const FIXED_POINTS: [(usize, (i32, i32)); 3] =
            [(1, (47, 30)), (2, (29, 59)), (3, (56, 35))];
        aoc::timed!(2, solve::<2>, &input, Some(2026), Some(FIXED_POINTS));
    }
}

#[cfg(test)]
mod tests {

    use super::*;

    #[test]
    fn test_samples() {
        let sample_input = "
        7-8
        6-9,8
        1-4,6
        5-7,6,2
        9-2,4
        3-1
        8-3";
        assert_eq!(solve::<1>(sample_input, None, None), "6");

        const SAMPLE_FIXED_POINTS: [(usize, (i32, i32)); 3] =
            [(1, (11, 20)), (2, (10, 22)), (3, (12, 20))];
        assert_eq!(
            solve::<2>(sample_input, Some(7), Some(SAMPLE_FIXED_POINTS)),
            "12,22"
        );
    }
}
