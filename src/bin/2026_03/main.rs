use aoc::{common, grid::Grid};

fn vector(a1: &(usize, usize), a2: &(usize, usize)) -> (i64, i64) {
    (a2.0 as i64 - a1.0 as i64, a2.1 as i64 - a1.1 as i64)
}

fn vector_sum(v1: &(i64, i64), v2: &(i64, i64)) -> (i64, i64) {
    (v1.0 + v2.0, v1.1 + v2.1)
}

fn l2_distance_squared(v1: &(usize, usize), v2: &(usize, usize)) -> i64 {
    let dx = v1.0 as i64 - v2.0 as i64;
    let dy = v1.1 as i64 - v2.1 as i64;
    dx * dx + dy * dy
}

fn solve2(input: &str) -> usize {
    let grid = Grid::from_str(input, |c| c);
    let mut ans = 0;

    let pox = grid.positions(&'#');
    for (i, a1) in pox.iter().enumerate() {
        for (j, a2) in pox.iter().enumerate().skip(i + 1) {
            let v12 = vector(a1, a2);
            let side_length1 = l2_distance_squared(a1, a2);
            for (k, a3) in pox.iter().enumerate().skip(j + 1) {
                let side_length2 = l2_distance_squared(a1, a3);
                // Sides
                if side_length1 != side_length2 {
                    continue;
                }
                let v13 = vector(a1, a3);
                let diagonal_length1 = l2_distance_squared(a2, a3);
                for (_, a4) in pox.iter().enumerate().skip(k + 1) {
                    // Diagonals
                    let diagonal_length2 = l2_distance_squared(a1, a4);
                    if diagonal_length1 != diagonal_length2 {
                        continue;
                    }

                    let v14 = vector(a1, a4);
                    let v4 = vector_sum(&v12, &v13);

                    if v14.0 == v4.0 && v14.1 == v4.1 {
                        ans += 1;
                    }
                }
            }
        }
    }

    ans
}

fn solve1(input: &str) -> usize {
    let grid = Grid::from_str(input, |c| c);
    let mut ans = 0;
    for i in 0..grid.rows {
        for j in 0..grid.cols {
            for l in 1..grid.rows.min(grid.cols) {
                if i + l >= grid.rows {
                    continue;
                }
                if j + l >= grid.cols {
                    continue;
                }

                if grid.get(&(i, j)) == '#'
                    && grid.get(&(i + l, j)) == '#'
                    && grid.get(&(i, j + l)) == '#'
                    && grid.get(&(i + l, j + l)) == '#'
                {
                    ans += 1;
                }
            }
        }
    }
    ans
}

fn main() {
    if let Some(input) = common::get_input() {
        common::timed(&input, solve1, true);
        common::timed(&input, solve2, false);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_samples_part1() {
        let sample_input1 = "
        #...#
        .....
        .....
        .....
        #...#";
        let sample_input2 = "
        .#..#
        .....
        .....
        .#..#
        .....";
        let sample_input3 = "
        .....
        .....
        .##..
        .##..
        .....";
        let sample_input4 = "
        #.###
        .##.#
        ##.##
        .#.#.
        .##.#";
        let sample_input5 = "
        #..#
        .##.
        .##.
        #..#";
        let sample_input6 = "
        #...#
        .....
        ..#.#
        .....
        #.#.#";
        let sample_input7 = "
        #...#..
        .......
        ..#...#
        .......
        #...#..
        .......
        ..#...#";
        let sample_input8 = "
        .##..
        .##.#
        .....
        #.##.
        ..##.";
        let sample_input9 = "
        #.#.#
        .....
        #.#.#
        .....
        #.#.#";
        let sample_input10 = "
        #####
        #####
        #####
        #####
        #####";

        assert_eq!(solve1(sample_input1), 1);
        assert_eq!(solve1(sample_input2), 1);
        assert_eq!(solve1(sample_input3), 1);
        assert_eq!(solve1(sample_input4), 1);
        assert_eq!(solve1(sample_input5), 2);
        assert_eq!(solve1(sample_input6), 2);
        assert_eq!(solve1(sample_input7), 2);
        assert_eq!(solve1(sample_input8), 2);
        assert_eq!(solve1(sample_input9), 5);
        assert_eq!(solve1(sample_input10), 30);
    }

    #[test]
    fn test_samples_part2() {
        let sample_input1 = "
        #...#
        .....
        .....
        .....
        #...#";
        let sample_input2 = "
        .#...
        ....#
        .....
        #....
        ...#.";
        let sample_input3 = "
        ..#..
        .....
        #...#
        .....
        ..#..";
        let sample_input4 = "
        ....#..
        .......
        #......
        .......
        ......#
        .......
        ..#....";
        let sample_input5 = "
        #..#..#
        .......
        .......
        #..#..#
        .......
        .......
        #..#..#";
        let sample_input6 = "
        ..#....
        ....#..
        .#....#
        ...#...
        #....#.
        ..#....
        ....#..";
        let sample_input7 = "
        #.###
        .##.#
        ##.##
        .#.#.
        .##.#";
        let sample_input8 = "
        #######
        #######
        #######
        #######
        #######
        #######
        #######";

        assert_eq!(solve2(sample_input1), 1);
        assert_eq!(solve2(sample_input2), 1);
        assert_eq!(solve2(sample_input3), 1);
        assert_eq!(solve2(sample_input4), 1);
        assert_eq!(solve2(sample_input5), 6);
        assert_eq!(solve2(sample_input6), 6);
        assert_eq!(solve2(sample_input7), 5);
        assert_eq!(solve2(sample_input8), 196);
    }
}
