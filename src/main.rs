use core::panic;
use std::hash::Hash;
use std::collections::HashSet;

fn main() {
    // day3();
    day4();
}

fn day4() -> Result<(), Box<dyn std::error::Error>> {
    let file = std::fs::read_to_string("src/day4.txt")?;

    #[derive(Hash, PartialEq, Eq, Debug, Clone, Copy)]
    struct V2 {
        x: i32,
        y: i32,
    }

    impl V2 {
        fn is_index(&self, max_bounds: V2) -> bool {
            self.x >= 0 && self.x < max_bounds.x && self.y >= 0 && self.y < max_bounds.y
        }
    }

    const NEIGHBOURS: [V2; 8] = [
        V2 { x: -1, y: -1 },
        V2 { x: 0, y: -1 },
        V2 { x: 1, y: -1 },
        V2 { x: -1, y: 1 },
        V2 { x: 0, y: 1 },
        V2 { x: 1, y: 1 },
        V2 { x: -1, y: 0 },
        V2 { x: 1, y: 0 },
    ];

    let mut line_ln = 0;

    let coords = file
        .trim()
        .split('\n')
        .enumerate()
        .map(|(row_idx, ln)| {
            println!("{ln}::{}", ln.len());
            line_ln = ln.len();
            ln.chars()
                .enumerate()
                .filter_map(|(col_idx, ch)| {
                    (ch == '@').then(|| V2 {
                        x: row_idx as i32,
                        y: col_idx as i32,
                    })
                })
                .collect::<Vec<V2>>()
        })
        .flatten()
        .collect::<HashSet<V2>>();

    assert!(
        coords.len()
            == file
                .chars()
                .fold(0, |cnt, ch| if ch == '@' { cnt + 1 } else { cnt })
    );

    // println!("{coords:?}");

    let mut matched: HashSet<V2> = HashSet::new();
    let mut rollco = 0;

    for coord in &coords {
        let nbors = NEIGHBOURS
            .iter()
            .filter_map(|nbor| {
                let c = V2 {
                    x: nbor.x + coord.x,
                    y: nbor.y + coord.y,
                };

                if c.is_index(V2 {
                    x: line_ln as i32,
                    y: line_ln as i32,
                }) {
                    Some(c)
                } else {
                    None
                }

                // c.is_index(V2 {
                //     x: line_ln as i32,
                //     y: line_ln as i32,
                // })
                // .then(|| {
                //     c
                // })
            })
            .collect::<HashSet<_>>();

        // println!("found {} nbors", nbors.len());

        let nbors_count = coords.intersection(&nbors).fold(0, |cnt, _| cnt + 1);

        if nbors_count < 4 {
            matched.insert(coord.clone());
            rollco += 1;
        }
    }

    let mut buf = file
        .split('\n')
        .map(|ln| ln.chars().collect())
        .collect::<Vec<Vec<char>>>();

    for m in matched {
        println!("{m:?} WHERE???");
        buf[m.x as usize][m.y as usize] = 'X';
    }

    let picture: String = buf
        .iter()
        .map(|charvec| charvec.into_iter().collect::<String>())
        .collect::<Vec<_>>()
        .join("\n");

    println!("{picture}");
    println!("roll count: {rollco}");

    Ok(())
}

fn day3() -> Result<(), Box<dyn std::error::Error>> {
    let file = std::fs::read_to_string("src/day3.txt")?;

    let lines = file.trim().split('\n').map(|ln| {
        ln.chars()
            .map(|char| char.to_digit(10).unwrap())
            .collect::<Vec<_>>()
    });

    let answer = lines
        .map(|digits| {
            let mut batts = vec![];

            let mut cursor = 0;
            for i in 0..12 {
                // n n n n n n n ...... n x 12
                //
                let window = &digits[cursor..(digits.len() - 11 + i)];

                let (idx_found, max) = window
                    .iter()
                    .enumerate()
                    .rev()
                    .max_by_key(|j| *j.1)
                    .unwrap();

                batts.push(*max);
                cursor += idx_found + 1;
            }

            let joltage = batts
                .iter()
                .filter_map(|d| char::from_digit(*d, 10))
                .collect::<String>()
                .parse::<u64>()
                .unwrap();
            joltage
        })
        .sum::<u64>();

    println!("{answer}");
    Ok(())
}

fn day2part2() {
    let input = std::fs::read_to_string("src/day2.txt").unwrap();

    let ranges = input
        .split(",")
        .map(|range| {
            let mut r = range.split("-").take(2);

            let from: u64 = r.next().unwrap().parse().unwrap();
            let to: u64 = r.next().unwrap().parse().unwrap();

            from..=to
        })
        .flatten()
        .collect::<Vec<_>>();

    println!("{ranges:?}");

    let mut total = 0;

    // for range in ranges.into_iter() {
    //     for id in range.into_iter() {
    //         let id_str = id.to_string();
    //         let half = id_str.len() / 2;
    //         for limit in 0..half {

    //         }

    //     }
    // }

    // let solution: u64 = ranges
    //     .into_par_iter()
    //     .map(|ids| {
    //         let mut total = 0;
    //         for id in ids.into_iter() {
    //             let id_str = id.to_string();
    //             let half = id_str.len() / 2;

    //             for limit in 0..half {
    //                 if id_str.len().rem_euclid(limit + 1) == 0 {
    //                     let all_match = id_str[0..=limit]
    //                         .chars()
    //                         .cycle()
    //                         .zip(id_str.chars())
    //                         .all(|(a, b)| a == b);
    //                     if all_match {
    //                         total += id;
    //                         break;
    //                     }
    //                 }
    //             }
    //         }
    //         total
    //     })
    //     .sum();

    // solution.to_string()
}

fn day1() {
    let file = std::fs::read_to_string("src/day1.txt").unwrap();

    let commands = file
        .split("\n")
        .filter_map(|str| {
            if str.len() == 0 {
                return None;
            }
            let (command, num) = str.split_at(1);

            Some((command, num.parse::<usize>().unwrap()))
        })
        .fold((50, 0, 0), |(mut dial, mut fst, mut snd), (cmd, val)| {
            match cmd {
                "L" => {
                    let rev = (100 - dial) % 100;
                    snd += (rev + val) / 100;
                    dial = (100 + dial - val % 100) % 100;
                }
                "R" => {
                    snd += (dial + val) / 100;
                    dial = (dial + val) % 100;
                }
                _ => panic!("malformed"),
            };

            if dial == 0 {
                fst += 1
            }

            (dial, fst, snd)
        });

    println!("{}:{}", commands.1, commands.2);
}

fn day2() {
    let file = std::fs::read_to_string("src/day2.txt").unwrap();
    let parse_range = |range: &str| {
        let mut range = range.split("-").take(2);
        let from: usize = range.next().unwrap().parse().unwrap();
        let to: usize = range.next().unwrap().parse().unwrap();
        (from, to)
    };

    let part_one = |mut sum_of_invalid_ids: usize, id_range: &str| {
        let (from, to) = parse_range(id_range);

        for i in from..=to {
            let s = i.to_string();
            if s.len() % 2 == 0 {
                let mid = s.len() / 2;
                if s[0..mid] == s[mid..] {
                    sum_of_invalid_ids += i
                }
            }
        }

        sum_of_invalid_ids
    };

    // let part_two = |mut sum_of_invalid_ids: usize, id_range: &str| {
    //     let (from, to) = parse_range(id_range);

    //     for ids in from..=to {
    //         for id in ids. {
    //             let id_str = id.
    //         }
    //         let num_string = num.to_string();
    //         let max_chunk_len = if is_prime(num_string.len()) {
    //             1
    //         } else {
    //             num_string.len() / 2
    //         };

    //         println!("from:{from}|to:{to}|num:{num}|maxchunk:{max_chunk_len}");

    //         for chunk_len in 1..max_chunk_len {
    //             let mut hs = HashSet::new();
    //             for char in num_string.as_bytes().chunks_exact(chunk_len) {
    //                 hs.insert(char);
    //             }

    //             if hs.len() == 1 {
    //                 sum_of_invalid_ids += num
    //             }
    //         }
    //     }

    //     sum_of_invalid_ids
    // };

    // let ranges = file.split(",").fold(0, part_two);

    // println!("{ranges}");
}
