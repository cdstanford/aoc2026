//!
//! Day 12:
//! Recursive fractal maze
//!

use std::{
    borrow::Cow,
    collections::{BinaryHeap, HashMap, HashSet},
    iter,
    rc::Rc,
};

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

/*
    Parsing
*/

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

/*
    Part 1 solution

    - Dijkstra to find all shortest paths which make progress through the grid
    - Memoize recursive calls
*/

type RecursionHeight = u8;
type XPos = i128;
type YPos = i128;
type Dist = usize;
const START_RECURSION_HEIGHT: RecursionHeight = 9;

type RecArg = (RoomId, RecursionHeight);
type RecResult = Rc<HashMap<XPos, Vec<(XPos, YPos, Dist)>>>;

#[derive(Debug)]
pub struct RoomGraph {
    grid_size: usize,
    rooms: HashMap<RoomId, Room>,
    // cache for recursive search
    cache: HashMap<RecArg, RecResult>,
}

impl RoomGraph {
    pub fn new(rooms: HashMap<RoomId, Room>) -> Self {
        debug_assert!(!rooms.is_empty());
        let grid_size = rooms.values().next().unwrap().grid_size;
        debug_assert!(rooms.values().all(|r| r.grid_size == grid_size));
        let cache = HashMap::new();
        Self { grid_size, rooms, cache }
    }

    /*
        Input: room ID, recursion depth
        Output: Map from all points on the edge of the grid to
        all shortest paths to a point just outside the grid.
    */
    pub fn find_all_paths(
        &mut self,
        room_id: RoomId,
        recursion_height: RecursionHeight,
    ) -> RecResult {
        if let Some(result) = self.cache.get(&(room_id, recursion_height)) {
            return Rc::clone(result);
        }
        let result = self.find_all_paths_rec(room_id, recursion_height);
        self.cache.insert((room_id, recursion_height), Rc::clone(&result));
        result
    }

    fn find_all_paths_rec(
        &mut self,
        room_id: RoomId,
        recursion_height: RecursionHeight,
    ) -> RecResult {
        if recursion_height == 0 {
            return self.find_all_paths_base(room_id);
        }

        // Iterate through local_x and local_y positions
        // from all 4 ends of the grid
        // Get sub_x and sub_y positions from recursion
        let g = self.grid_size;
        let left_side = (0..g).map(|i| (i, 0));
        let right_side = (0..g).map(|i| (i, g - 1));
        let top_side = (0..g).map(|i| (0, i));
        let bottom_side = (0..g).map(|i| (g - 1, i));
        let sides =
            left_side.chain(right_side).chain(top_side).chain(bottom_side);

        todo!()

        // let mut to_visit = BinaryHeap::new();
        // let mut visited = HashSet::new();

        // for (local_x, local_y) in sides {
        // }

        // for (local_x, sub_x, local_y, sub_y) in
    }

    fn find_all_paths_base(&self, _room_id: RoomId) -> RecResult {
        todo!()
    }
}

pub fn solve_part1(rooms: HashMap<RoomId, Room>) -> usize {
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
