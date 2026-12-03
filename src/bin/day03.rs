use std::{
    env, fs,
    io::{self, Read},
};

fn main() -> io::Result<()> {
    let path = env::args()
        .nth(1)
        .unwrap_or_else(|| "inputs/day03.txt".to_owned());
    let input = if path == "-" {
        let mut input = String::new();
        io::stdin().read_to_string(&mut input)?;
        input
    } else {
        fs::read_to_string(path)?
    };

    let map = parse_map(&input)?;
    println!("Part 1: {}", part1(&map));
    println!("Part 2: {}", part2(&map));
    Ok(())
}

fn parse_map(input: &str) -> io::Result<Vec<Vec<u8>>> {
    let mut map = Vec::new();
    for line in input.lines() {
        let row: Vec<u8> = line
            .bytes()
            .map(|cell| match cell {
                b'#' => Ok(1),
                b'.' => Ok(0),
                _ => Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "Карта может содержать только '#' и '.'",
                )),
            })
            .collect::<io::Result<_>>()?;
        if row.is_empty()
            || map
                .first()
                .is_some_and(|first: &Vec<u8>| first.len() != row.len())
        {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "Карта должна быть прямоугольной с непустыми строками",
            ));
        }
        map.push(row);
    }
    Ok(map)
}

#[allow(clippy::needless_range_loop)]
fn part1(map: &[Vec<u8>]) -> u64 {
    let mut count = 0;
    for i in 0..map.len() {
        for j in 0..map[i].len() {
            let _cell = map[i][j];
            if map[i][j] == 1 {
                for k in 1..(map[i].len() - j).min(map.len() - i) {
                    if map[i][j + k] == 1 && map[i + k][j] == 1 && map[i + k][j + k] == 1 {
                        count += 1;
                    }
                }
            }
        }
    }
    count
}

#[allow(clippy::needless_range_loop)]
fn part2(map: &[Vec<u8>]) -> u64 {
    let mut count = 0;
    for i in 0..map.len() {
        for j in 0..map[i].len() {
            if map[i][j] == 1 {
                for dx in 1..(map[i].len() - j).min(map.len() - i) {
                    for dy in 0..=j.min(map.len() - i - dx - 1) {
                        // Вершины: верхняя, правая, левая и нижняя.
                        if map[i + dy][j + dx] == 1
                            && map[i + dx][j - dy] == 1
                            && map[i + dx + dy][j + dx - dy] == 1
                        {
                            count += 1;
                        }
                    }
                }
            }
        }
    }
    count
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = include_str!("../../examples/day03.txt");

    #[test]
    fn parses_example_map() {
        assert_eq!(
            parse_map(EXAMPLE).unwrap(),
            vec![
                vec![1, 0, 1, 0, 1],
                vec![0, 0, 0, 0, 0],
                vec![1, 0, 1, 0, 1],
                vec![0, 0, 0, 0, 0],
                vec![1, 0, 1, 0, 1],
            ]
        );
    }

    #[test]
    fn example_part1() {
        assert_eq!(part1(&parse_map(EXAMPLE).unwrap()), 5);
    }

    #[test]
    fn part2_includes_rotated_square_in_example() {
        // К пяти обычным квадратам добавляется квадрат из середин сторон карты.
        assert_eq!(part2(&parse_map(EXAMPLE).unwrap()), 6);
    }

    #[test]
    fn no_squares_in_empty_or_single_cell_maps() {
        for input in ["", ".", "#", "###", "#\n#\n#"] {
            let map = parse_map(input).unwrap();
            assert_eq!(part1(&map), 0);
            assert_eq!(part2(&map), 0);
        }
    }

    #[test]
    fn parses_empty_map() {
        assert!(parse_map("").unwrap().is_empty());
    }

    #[test]
    fn parses_crlf_and_single_cells() {
        assert_eq!(parse_map("#\r\n.\r\n").unwrap(), vec![vec![1], vec![0]]);
    }

    #[test]
    fn rejects_invalid_maps() {
        for input in ["#x", "##\n.", "\n", "#\n\n"] {
            assert_eq!(
                parse_map(input).unwrap_err().kind(),
                io::ErrorKind::InvalidData
            );
        }
    }
}
