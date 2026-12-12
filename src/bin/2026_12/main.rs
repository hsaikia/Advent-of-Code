use std::collections::{BTreeMap, HashSet, VecDeque};

use aoc::{common, grid::Grid};

const NEWS: [(i32, i32); 4] = [(-1, 0), (0, 1), (0, -1), (1, 0)];
const REVERSE_DIR: [usize; 4] = [3, 2, 1, 0];

fn shortest_path_recursive(
    grid: &Grid<char>,
    start: (usize, usize),
    entry_dir: usize, // From N, E, W or S
    end: (usize, usize),
    exit_dir: usize,
    depth: usize,
    sp_map: &BTreeMap<(char, usize, usize, usize), usize>,
) -> Option<usize> {
    let mut queue = VecDeque::new();
    queue.push_back((start, entry_dir, 0));
    let mut seen = HashSet::new();
    while let Some((top, dir_in, len)) = queue.pop_front() {
        let ch = grid.get(&top);
        if end == top {
            if let Some(s) = sp_map.get(&(ch, dir_in, exit_dir, depth - 1)) {
                return Some(len + s);
            } else {
                return None;
            }
        }

        if seen.contains(&top) {
            continue;
        }

        seen.insert(top);

        for dir_out in 0..4 {
            if dir_out == dir_in {
                continue;
            }

            let cx = top.0 as i32 + NEWS[dir_out].0;
            let cy = top.1 as i32 + NEWS[dir_out].1;

            if cx < 0 || cy < 0 || cx >= grid.rows as i32 || cy >= grid.cols as i32 {
                continue;
            }

            if let Some(s) = sp_map.get(&(ch, dir_in, dir_out, depth - 1)) {
                queue.push_back(((cx as usize, cy as usize), REVERSE_DIR[dir_out], len + *s));
            }
        }
    }
    None
}

fn shortest_path(grid: &Grid<char>, start: (usize, usize), end: (usize, usize)) -> Option<usize> {
    let mut queue = VecDeque::new();
    queue.push_back((start, 1));

    let mut seen = HashSet::new();

    while let Some((top, len)) = queue.pop_front() {
        if end == top {
            return Some(len);
        }

        if seen.contains(&top) {
            continue;
        }

        seen.insert(top);

        let neighbor_cells = grid.adjacent_4(&top);
        for nbs in neighbor_cells {
            if grid.get(&nbs) == '.' {
                queue.push_back((nbs, len + 1));
            }
        }
    }
    None
}

fn solve(input: &str) -> usize {
    let sets: Vec<&str> = input.split("\n\n\n").collect();

    let mut map: BTreeMap<char, (Grid<char>, Grid<char>)> = BTreeMap::new();
    let mut grid_size = 0;

    for set in &sets {
        let chunks: Vec<&str> = set.split("\n\n").collect();
        let id: char = chunks[0].trim().chars().nth(6).unwrap();
        let grid1 = Grid::from_str(chunks[1], |c| c);
        let grid2 = Grid::from_str(chunks[2], |c| c);
        grid_size = grid1.rows;
        map.insert(id, (grid1, grid2));
    }

    let entry_exist_points = [
        (0, grid_size / 2),             // North / Up (0)
        (grid_size / 2, grid_size - 1), // East / Right (1)
        (grid_size / 2, 0),             // West / Left (2)
        (grid_size - 1, grid_size / 2), // South / Down (3)
    ];

    let mut shortest_map = BTreeMap::new();
    for (id, (_, g)) in map.iter() {
        for i in 0..4 {
            for j in i + 1..4 {
                if let Some(sp) = shortest_path(g, entry_exist_points[i], entry_exist_points[j]) {
                    shortest_map.insert((*id, i, j, 0), sp);
                    shortest_map.insert((*id, j, i, 0), sp);
                }
            }
        }
    }

    for depth in 1..10 {
        for (id, (g, _)) in map.iter() {
            for i in 0..4 {
                for j in i + 1..4 {
                    if let Some(sp) = shortest_path_recursive(
                        g,
                        entry_exist_points[i],
                        i,
                        entry_exist_points[j],
                        j,
                        depth,
                        &shortest_map,
                    ) {
                        shortest_map.insert((*id, i, j, depth), sp);
                        shortest_map.insert((*id, j, i, depth), sp);
                    }
                }
            }
        }
    }

    shortest_map.get(&('T', 1, 2, 9)).unwrap() - 1
}

fn main() {
    if let Some(input) = common::get_input() {
        aoc::timed!(1, solve, &input);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_samples() {
        let sample_input = "
            Room \"T\":

            92tt9
            2929t
            TTt2T
            ttt29
            99t9t

            ##.##
            ##..#
            ..#..
            #...#
            ##.##


            Room \"t\":

            t9tt9
            9t2tt
            t9t9t
            tt22t
            9tt29

            ##.##
            ##..#
            ..#..
            #..##
            ##.##


            Room \"9\":

            92229
            ttt9t
            t2ttt
            t9t29
            9tt9t

            ##.##
            ###.#
            ..#..
            #.###
            ##.##


            Room \"2\":

            92299
            222t2
            222t2
            9t222
            29229

            ##.##
            #..##
            ..#..
            ##..#
            ##.##";
        assert_eq!(solve(sample_input), 19472200);
    }
}
