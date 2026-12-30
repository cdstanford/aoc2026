//!
//! Day 12:
//! Recursive fractal maze
//!

use std::{collections::HashMap, iter};

use crate::util;

type RoomId = char;

#[derive(Debug, Clone)]
pub struct Room {
    grid_size: usize,
    mundane: Vec<Vec<bool>>,
    recursive: Vec<Vec<RoomId>>,
}

impl Room {
    pub fn new(mundane: Vec<Vec<bool>>, recursive: Vec<Vec<RoomId>>) -> Self {
        let grid_size = mundane.len();
        debug_assert_eq!(recursive.len(), grid_size);
        debug_assert!(mundane.iter().all(|v| v.len() == grid_size));
        debug_assert!(recursive.iter().all(|v| v.len() == grid_size));
        Self { grid_size, mundane, recursive }
    }
}

fn consume_newline(lines: &mut impl Iterator<Item = String>) {
    let line = lines.next();
    debug_assert_eq!(line, Some("".to_string()));
}

pub fn parse_input() -> HashMap<RoomId, Room> {
    let mut lines = util::get_input_lines("input/day12.txt")
        .chain(iter::repeat_n("".to_string(), 2));
    let mut rooms = HashMap::new();
    while let Some(line) = lines.next() {
        debug_assert!(line.starts_with("Room \""));
        let room_id_str = &line[6..];
        debug_assert_eq!(room_id_str.len(), 3);
        debug_assert!(room_id_str.ends_with("\":"));
        let room_id = room_id_str.chars().next().unwrap();
        consume_newline(&mut lines);

        let mut recursive: Vec<Vec<_>> = Vec::new();
        while let line = lines.next().expect("expected room line")
            && !line.is_empty()
        {
            recursive.push(line.into_chars().collect());
        }

        let mut mundane: Vec<Vec<_>> = Vec::new();
        while let line = lines.next().expect("expected room line")
            && !line.is_empty()
        {
            mundane.push(
                line.into_chars()
                    .map(|b| match b {
                        '#' => true,
                        '.' => false,
                        x => panic!("unexpected char: {}", x),
                    })
                    .collect(),
            );
        }

        rooms.insert(room_id, Room::new(mundane, recursive));

        consume_newline(&mut lines);
    }
    rooms
}

pub fn solve_part1(_rooms: HashMap<RoomId, Room>) -> usize {
    todo!()
}

pub fn solve_part2() -> usize {
    todo!()
}

pub fn main() {
    let rooms = parse_input();

    // println!("{:?}", rooms);

    println!("Part 1 answer: {}", solve_part1(rooms));
    // println!("Part 2 answer: {}", solve_part2());
}
