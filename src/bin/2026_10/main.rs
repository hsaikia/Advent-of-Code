use std::{
    cmp::Reverse,
    collections::{HashSet, VecDeque},
};

use aoc::{common, grid::Grid};
use priority_queue::PriorityQueue;

fn distance(grid: &Grid<char>, starts: &[(usize, usize)], ends: &[(usize, usize)]) -> i64 {
    let mut ans = 0;
    for (start, end) in starts.iter().zip(ends.iter()) {
        ans += shortest_path(grid, *start, *end).len() as i64
    }
    ans
}

fn shortest_path(
    grid: &Grid<char>,
    start: (usize, usize),
    end: (usize, usize),
) -> Vec<(usize, usize)> {
    let mut queue = VecDeque::new();
    queue.push_back((start, vec![]));

    let mut seen = HashSet::new();

    while let Some((top, path)) = queue.pop_front() {
        if end == top {
            return path;
        }

        if seen.contains(&top) || grid.get(&top) == 'S' {
            continue;
        }

        seen.insert(top);

        let neighbor_cells = grid.adjacent_4(&top);
        for nbs in neighbor_cells {
            if grid.get(&nbs) == '.' || grid.get(&nbs) == 'S' {
                let mut path_clone = path.clone();
                path_clone.push(nbs);
                queue.push_back((nbs, path_clone));
            }
        }
    }
    vec![]
}

fn robot_individual_paths(grid: &Grid<char>) -> Vec<Vec<(usize, usize)>> {
    let mut paths = vec![];
    let start_positions = grid.positions(&'@');
    let end_positions = grid.positions(&'S');
    for (start, end) in start_positions.iter().zip(end_positions.iter()) {
        // The correct (start,end) positions line up for the given input
        paths.push(shortest_path(grid, *start, *end));
    }
    paths
}

fn solve<const PART: usize>(input: &str) -> usize {
    let maps: Vec<&str> = input.split("\n\n").collect();

    let mut total_steps1 = vec![];
    let mut total_steps2 = vec![];
    for map in maps {
        let grid = Grid::from_str(map, |c| c);
        let mut paths = vec![];

        paths = robot_individual_paths(&grid);
        let path_length_sum = paths.iter().map(|p| p.len()).sum();

        total_steps1.push(path_length_sum);

        if PART == 2 {
            let start_positions = grid.positions(&'@');
            let end_positions = grid.positions(&'S');

            let mut steps = Vec::new();
            let mut queue = PriorityQueue::new();
            queue.push((start_positions.clone(), 0), Reverse(0));

            let mut seen = HashSet::new();

            while let Some(((top, len), _w)) = queue.pop() {
                //println!("Path Length {} | Queue Size {}", len, queue.len());
                if !steps.is_empty() && len >= *steps.iter().min().unwrap() {
                    continue;
                }

                if end_positions.iter().all(|x| top.contains(x)) {
                    steps.push(len);
                    break;
                }

                if seen.contains(&top) {
                    continue;
                }

                seen.insert(top.clone());

                for dir in [(0, 1), (1, 0), (-1, 0), (0, -1)] {
                    let mut new_pos = Vec::new();
                    for pos in top.iter() {
                        //println!("{:?}", pos);
                        let cx = pos.0 as i32 + dir.0;
                        let cy = pos.1 as i32 + dir.1;

                        //println!("Testing {},{}", cx, cy);

                        if cx < 0 || cy < 0 || cx >= grid.rows as i32 || cy >= grid.cols as i32 {
                            new_pos.push(*pos);
                            continue;
                        }

                        if grid.get(&(cx as usize, cy as usize)) == '#' {
                            new_pos.push(*pos);
                            continue;
                        }

                        new_pos.push((cx as usize, cy as usize));
                    }

                    if !seen.contains(&new_pos) {
                        queue.push(
                            (new_pos.clone(), len + 1),
                            // This A* heuristic works, with N = 8. For N = 2 or 4 it apprently doesn't work (on the second map). The hardest map is the second one.
                            Reverse(8 * (len + 1) + distance(&grid, &new_pos, &end_positions)), //
                        );
                    }
                }
            }
            //println!("Steps : {:?}", steps);
            total_steps2.push(*steps.iter().min().unwrap() as usize);
        }
    }

    if PART == 1 {
        println!("{:?}", total_steps1);
        total_steps1.iter().product()
    } else {
        println!("{:?}", total_steps2);
        total_steps2.iter().product()
    }
}

fn main() {
    if let Some(input) = common::get_input() {
        aoc::timed!(1, solve::<1>, &input);
        aoc::timed!(2, solve::<2>, &input);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_samples() {
        let sample_input = "
        ###################
        #@#...#@....#@....#
        #.#.#.#.###.#.#####
        #...#.#.#.#.#.#...#
        #.#####.#.#.#.#.#.#
        #....S#...#S#...#S#
        ###################

        #########################
        #@..#.#@....#@..#.#@....#
        #.###.#.#####.#.#.#####.#
        #.....#.#...#.#.#.#.#...#
        #####.#.#.###.###.#.#.###
        #....S#....S#....S#....S#
        #########################

        #########################
        #@..#...#@....#.#@......#
        #.#.#.#.#.#####.#.#.#####
        #.#...#.#.#.....#.#.....#
        #.#######.#.###.#.#####.#
        #...#...#.#...#.#.#...#.#
        #.#.#.###.###.#.#.###.#.#
        #.#....S#.....#S#...#..S#
        #########################
";
        assert_eq!(solve::<1>(sample_input), 48384);
        assert_eq!(solve::<2>(sample_input), 11424);
    }
}
