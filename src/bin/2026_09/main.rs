use std::collections::{BTreeMap, HashMap};

use aoc::{common, grid::Grid};

// x -> down
// y -> right
// NEWS -> up (0, -1) right (1, 0), left (-1, 0), down (0, 1)
//

const NEWS: [(i32, i32); 4] = [(-1, 0), (0, 1), (0, -1), (1, 0)];
const REVERSE_DIR_IDX: [usize; 4] = [3, 2, 1, 0];

// part1
fn collapse(
    grid: &mut Grid<char>,
    neighbor_map: &HashMap<char, [Vec<char>; 4]>,
) -> BTreeMap<(usize, usize), Vec<char>> {
    let mut all_possibilities = BTreeMap::new();
    let mut break_loop;
    loop {
        break_loop = true;
        for i in 0..grid.rows {
            for j in 0..grid.cols {
                if grid.get(&(i, j)) != '.' {
                    continue;
                }

                let mut possibilities_all_directions = vec!['-', '|', 'F', 'J', 'L', '7'];

                for (dir_idx, dir) in NEWS.iter().enumerate() {
                    let nx = i as i32 + dir.0;
                    let ny = j as i32 + dir.1;

                    let n_ch =
                        if nx < 0 || ny < 0 || nx >= grid.rows as i32 || ny >= grid.cols as i32 {
                            '#'
                        } else {
                            grid.get(&(nx as usize, ny as usize))
                        };

                    if n_ch == '.' {
                        continue;
                    }

                    let opposite_dir_idx = REVERSE_DIR_IDX[dir_idx];

                    let possibilities = neighbor_map.get(&n_ch).unwrap()[opposite_dir_idx].clone();

                    possibilities_all_directions.retain(|x| possibilities.contains(x));
                }

                if possibilities_all_directions.len() == 1 {
                    grid.set(&(i, j), possibilities_all_directions[0]);
                    all_possibilities.remove(&(i, j));
                    break_loop = false;
                } else {
                    all_possibilities.insert((i, j), possibilities_all_directions);
                }
            }
        }
        if break_loop {
            break;
        }
    }
    all_possibilities
}

fn loop_length(grid: &Grid<char>, direction_map: &HashMap<char, Vec<usize>>) -> usize {
    // A single F must definitely exist
    for idx in grid.positions(&'F') {
        let mut dir = 1; // choosing right WLOG
        let mut path = vec![idx];
        let mut pos = idx;

        loop {
            if pos == *path.first().unwrap() && path.len() > 1 {
                return path.len();
            }

            // Move to the next cell in the direction provided
            let cx = pos.0 as i32 + NEWS[dir].0;
            let cy = pos.1 as i32 + NEWS[dir].1;

            if cx < 0 || cy < 0 || cx >= grid.rows as i32 || cy >= grid.cols as i32 {
                break;
            }

            let pos_new = (cx as usize, cy as usize);

            let ch = grid.get(&pos_new);

            if ch == '.' || ch == '#' {
                break;
            } else if ch == 'F' || ch == 'L' || ch == 'J' || ch == '7' || ch == '-' || ch == '|' {
                let mut directions = direction_map.get(&ch).unwrap().clone();
                assert!(directions.len() == 2);
                assert!(directions.contains(&REVERSE_DIR_IDX[dir]));
                directions.retain(|v| *v != REVERSE_DIR_IDX[dir]); // This must succeed
                assert!(directions.len() == 1); // Only one remaining direction
                pos = pos_new;
                dir = directions[0];
                path.push(pos_new);
            }
        }
    }

    0
}

fn solve<const PART: usize>(input: &str) -> usize {
    let mut connection_map = HashMap::new();
    connection_map.insert('|', vec![0, 3]);
    connection_map.insert('-', vec![1, 2]);
    connection_map.insert('F', vec![1, 3]);
    connection_map.insert('7', vec![2, 3]);
    connection_map.insert('J', vec![0, 2]);
    connection_map.insert('L', vec![0, 1]);

    let mut cost_map = HashMap::new();
    cost_map.insert('|', 2);
    cost_map.insert('-', 3);
    cost_map.insert('F', 5);
    cost_map.insert('7', 7);
    cost_map.insert('L', 11);
    cost_map.insert('J', 13);

    let mut neighbor_map: HashMap<char, [Vec<char>; 4]> = HashMap::new();
    neighbor_map.insert(
        '#',
        [
            vec!['-', 'J', 'L'],
            vec!['|', 'F', 'L'],
            vec!['|', 'J', '7'],
            vec!['-', 'F', '7'],
        ],
    );
    neighbor_map.insert(
        '|',
        [
            vec!['|', 'F', '7'],
            vec!['|', 'F', 'L'],
            vec!['|', 'J', '7'],
            vec!['|', 'J', 'L'],
        ],
    );
    neighbor_map.insert(
        '-',
        [
            vec!['-', 'L', 'J'],
            vec!['-', 'J', '7'],
            vec!['-', 'L', 'F'],
            vec!['-', 'F', '7'],
        ],
    );
    neighbor_map.insert(
        'F',
        [
            vec!['-', 'J', 'L'],
            vec!['-', 'J', '7'],
            vec!['|', 'J', '7'],
            vec!['|', 'J', 'L'],
        ],
    );
    neighbor_map.insert(
        '7',
        [
            vec!['-', 'J', 'L'],
            vec!['|', 'L', 'F'],
            vec!['-', 'L', 'F'],
            vec!['|', 'J', 'L'],
        ],
    );
    neighbor_map.insert(
        'L',
        [
            vec!['|', 'F', '7'],
            vec!['-', 'J', '7'],
            vec!['|', 'J', '7'],
            vec!['-', 'F', '7'],
        ],
    );
    neighbor_map.insert(
        'J',
        [
            vec!['|', 'F', '7'],
            vec!['|', 'F', 'L'],
            vec!['-', 'F', 'L'],
            vec!['-', 'F', '7'],
        ],
    );

    let mut grid = Grid::from_str(input, |c| c);

    collapse(&mut grid, &neighbor_map);

    if PART == 2 {
        let total_path_length: usize = grid.rows * grid.cols - grid.positions(&'#').len();

        loop {
            let all_probable_options = collapse(&mut grid, &neighbor_map);

            if all_probable_options.is_empty() {
                break;
            }

            let mut all_probable_options_tmp = all_probable_options.clone();

            for (idx, opts) in all_probable_options.iter() {
                for opt in opts {
                    let mut grid_clone = grid.clone();
                    grid_clone.set(idx, *opt);
                    collapse(&mut grid_clone, &neighbor_map);
                    let l = loop_length(&grid_clone, &connection_map);
                    if l > 0 && l < total_path_length {
                        // Remove all options that end up creating a smaller internal loop
                        all_probable_options_tmp
                            .entry(*idx)
                            .and_modify(|v| v.retain(|x| x != opt));
                    }
                }
            }

            for (idx, opts) in all_probable_options_tmp.iter() {
                if opts.len() == 1 {
                    grid.set(idx, opts[0]);
                }
            }
        }
    }

    let mut ans = 0;
    for i in 0..grid.rows {
        for j in 0..grid.cols {
            if let Some(cost) = cost_map.get(&grid.get(&(i, j))) {
                ans += *cost * (1 + i + 1000 * j);
            }
        }
    }

    grid.print();

    ans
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
        let sample_input1 = "
        ...#..
        ......
        F...F.
        L..7..
        ......
        ...#..";
        let sample_input2 = "
        ..........
        .|.F..|...
        ..|....-..
        ...L.F-..J
        L...#...-.
        .....-...|
        ..7#L..|..
        |.........
        ..||..-.-.
        ..........";
        assert_eq!(solve::<1>(sample_input1), 290521);
        assert_eq!(solve::<2>(sample_input1), 662985);
        assert_eq!(solve::<1>(sample_input2), 1853455);
        assert_eq!(solve::<2>(sample_input2), 2663193);
    }
}
