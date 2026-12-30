//!
//! Day 12:
//! Recursive fractal maze
//!

use std::{
    borrow::Cow,
    collections::{BinaryHeap, HashMap, HashSet},
    iter,
    ops::Index,
    rc::Rc,
};

use crate::util;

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
    Rooms and coordinates
*/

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

type RecursionHeight = u32;
type Dist = usize;
type Pos = i128;
const START_RECURSION_HEIGHT: RecursionHeight = 9;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Point {
    pub x: Pos,
    pub y: Pos,
}

impl Point {
    pub fn in_range_strict(&self, side_len: usize) -> bool {
        self.x >= 0 && (self.x as usize) < side_len
    }

    pub fn in_range_weak(&self, side_len: usize) -> bool {
        self.x >= -1 && (self.x as usize) <= side_len
    }

    pub fn from_checked(x: usize, y: usize, side_len: usize) -> Self {
        let x = x as Pos;
        let y = y as Pos;
        let result = Self { x, y };
        debug_assert!(result.in_range_weak(side_len));
        result
    }

    // split a point into a local and sub-point
    pub fn split_checked(
        self,
        little_g: usize,
        sub_g: usize,
    ) -> (Point, Point) {
        debug_assert!(self.in_range_strict(little_g * sub_g));
        let local_x = (self.x as usize) / sub_g;
        let sub_x = (self.x as usize) % sub_g;
        let local_y = (self.y as usize) / sub_g;
        let sub_y = (self.y as usize) % sub_g;
        let local_p = Point::from_checked(local_x, local_y, little_g);
        let sub_p = Point::from_checked(sub_x, sub_y, sub_g);
        (local_p, sub_p)
    }

    // join a point from its local and sub-point
    pub fn join(self, sub_p: Self, little_g: usize, sub_g: usize) -> Self {
        debug_assert!(self.in_range_weak(little_g));
        debug_assert!(sub_p.in_range_weak(sub_g));
        todo!()
    }
}

impl<T> Index<Point> for Vec<Vec<T>> {
    type Output = T;

    fn index(&self, point: Point) -> &Self::Output {
        debug_assert!(point.x >= 0);
        debug_assert!(point.y >= 0);
        &self[point.x as usize][point.y as usize]
    }
}

/*
    RoomGraph and solution

    - Dijkstra to find all shortest paths which make progress through the grid:
        from LHS (APSP) and from arbitrary point (SSSP)
    - Memoize recursive calls
*/

// all shortest paths LHS to any of the 3 other sides
type RecArg1 = (RoomId, RecursionHeight);
type RecResult1 = Rc<HashMap<Point, Vec<(Dist, Point)>>>;

// all shortest paths from a specific point to any of 4 other sides
type RecArg2 = (RoomId, RecursionHeight, Point);
type RecResult2 = Rc<Vec<(Dist, Point)>>;

#[derive(Debug)]
pub struct RoomGraph {
    grid_size: usize,
    rooms: HashMap<RoomId, Room>,
    // caches for recursive search
    cache1: HashMap<RecArg1, RecResult1>,
    cache2: HashMap<RecArg2, RecResult2>,
}

impl RoomGraph {
    pub fn new(rooms: HashMap<RoomId, Room>) -> Self {
        debug_assert!(!rooms.is_empty());
        let grid_size = rooms.values().next().unwrap().grid_size;
        debug_assert!(rooms.values().all(|r| r.grid_size == grid_size));
        let cache1 = HashMap::new();
        let cache2 = HashMap::new();
        Self { grid_size, rooms, cache1, cache2 }
    }

    /// Input: room ID, recursion depth
    /// Output: Map from all viable points on the LHS of the grid to
    /// any of the other 3 sides.
    pub fn find_all_paths_lhs(
        &mut self,
        room_id: RoomId,
        recursion_height: RecursionHeight,
    ) -> RecResult1 {
        if let Some(result) = self.cache1.get(&(room_id, recursion_height)) {
            return Rc::clone(result);
        }
        let result = self.find_all_paths_lhs_rec(room_id, recursion_height);
        self.cache1.insert((room_id, recursion_height), Rc::clone(&result));
        result
    }

    pub fn find_all_paths_lhs_rec(
        &mut self,
        room_id: RoomId,
        recursion_height: RecursionHeight,
    ) -> RecResult1 {
        fn good_path(&(_d, p): &&(Dist, Point)) -> bool {
            p.y >= 0
        }

        let g = self.grid_size;
        let sub_g = self.grid_size.pow(recursion_height);

        if recursion_height == 0 {
            let sub_x = self.grid_size / 2;
            let sub_y = 0;
            let p0 = Point::from_checked(sub_x, sub_y, g);
            let mut result = HashMap::new();
            result.insert(
                p0,
                self.find_all_paths_from_base(room_id, p0)
                    .iter()
                    .filter(good_path)
                    .cloned()
                    .collect::<Vec<_>>(),
            );
            return Rc::new(result);
        }

        // Iterate through local_x positions from sub-calls
        // Get sub_x and sub_y positions from recursion

        let mut result = HashMap::new();
        for local_x in 0..g {
            let local_p = Point::from_checked(local_x, 0, g);
            let sub_room = self.rooms[&room_id].recursive[local_p];
            for &sub_p in
                self.find_all_paths_lhs(sub_room, recursion_height - 1).keys()
            {
                let p = Point::join(local_p, sub_p, g, sub_g);
                let paths: RecResult2 =
                    self.find_all_paths_from(room_id, recursion_height, p);
                let good_paths: Vec<_> =
                    paths.iter().filter(good_path).cloned().collect();
                if !good_paths.is_empty() {
                    result.insert(p, good_paths);
                }
            }
        }

        Rc::new(result)
    }

    /// Input: room ID, recursion depth, point on one of the 4 sides
    /// Output: List of shortest paths that go to any point just
    /// outside the grid.
    pub fn find_all_paths_from(
        &mut self,
        room_id: RoomId,
        recursion_height: RecursionHeight,
        point: Point,
    ) -> RecResult2 {
        let l = self.grid_size.pow(recursion_height + 1);
        debug_assert!(point.in_range_strict(l));

        if let Some(result) =
            self.cache2.get(&(room_id, recursion_height, point))
        {
            return Rc::clone(result);
        }
        let result =
            self.find_all_paths_from_rec(room_id, recursion_height, point);
        self.cache2
            .insert((room_id, recursion_height, point), Rc::clone(&result));
        result
    }

    fn find_all_paths_from_rec(
        &mut self,
        room_id: RoomId,
        recursion_height: RecursionHeight,
        point: Point,
    ) -> RecResult2 {
        if recursion_height == 0 {
            return self.find_all_paths_from_base(room_id, point);
        }

        todo!()
    }

    fn find_all_paths_from_base(
        &self,
        room_id: RoomId,
        point: Point,
    ) -> RecResult2 {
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
