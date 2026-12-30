//!
//! Day 12:
//! Recursive fractal maze
//!

use std::{
    cmp::Ordering,
    collections::{BinaryHeap, HashMap, HashSet, VecDeque},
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

type Dist = usize;
type Pos = i128;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Point {
    pub x: Pos,
    pub y: Pos,
}

impl Point {
    pub fn in_range_strict(&self, side_len: usize) -> bool {
        let side_len = side_len as Pos;
        self.x >= 0 && self.x < side_len
    }

    pub fn in_range_weak(&self, side_len: usize) -> bool {
        let side_len = side_len as Pos;
        self.x >= -1 && self.x <= side_len
    }

    pub fn new_strict(x: usize, y: usize, side_len: usize) -> Self {
        let x = x as Pos;
        let y = y as Pos;
        let result = Self { x, y };
        debug_assert!(result.in_range_strict(side_len));
        result
    }

    pub fn new_weak(x: Pos, y: Pos, side_len: usize) -> Self {
        let x = x as Pos;
        let y = y as Pos;
        let result = Self { x, y };
        debug_assert!(result.in_range_weak(side_len));
        result
    }

    // return true if point is a boundary point - outside
    // the boundary of the square
    pub fn is_boundary(&self, side_len: usize) -> bool {
        debug_assert!(self.in_range_weak(side_len));
        let side_len = side_len as Pos;
        self.x == -1 || self.x == side_len || self.y == -1 || self.y == side_len
    }

    // split a point into a local and sub-point
    pub fn split(self, little_g: usize, sub_g: usize) -> (Point, Point) {
        debug_assert!(self.in_range_strict(little_g * sub_g));
        let local_x = (self.x as usize) / sub_g;
        let sub_x = (self.x as usize) % sub_g;
        let local_y = (self.y as usize) / sub_g;
        let sub_y = (self.y as usize) % sub_g;
        let local_p = Point::new_strict(local_x, local_y, little_g);
        let sub_p = Point::new_strict(sub_x, sub_y, sub_g);
        (local_p, sub_p)
    }

    // join a point from its local and sub-point
    pub fn join(self, other: Self, little_g: usize, sub_g: usize) -> Self {
        debug_assert!(self.in_range_strict(little_g));
        debug_assert!(other.in_range_weak(sub_g));
        let x = self.x * (sub_g as Pos) + other.x;
        let y = self.y * (sub_g as Pos) + other.y;
        Point::new_weak(x, y, little_g * sub_g)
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
    Some types needed for the development below
*/

type RecursionHeight = u32;

// all shortest paths LHS to any of the 3 other sides
type RecArg1 = (RoomId, RecursionHeight);
type RecResult1 = Rc<HashMap<Point, Vec<DistPoint>>>;

// all shortest paths from a specific point to any of 4 other sides
type RecArg2 = (RoomId, RecursionHeight, Point);
type RecResult2 = Rc<Vec<DistPoint>>;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct DistPoint(Dist, Point);

impl Ord for DistPoint {
    fn cmp(&self, other: &Self) -> Ordering {
        other.0.cmp(&self.0)
    }
}

impl PartialOrd for DistPoint {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl DistPoint {
    pub fn neighbors(self, side_len: usize) -> impl IntoIterator<Item = Self> {
        debug_assert!(self.1.in_range_strict(side_len));
        let Self(d, Point { x, y }) = self;
        vec![
            Self(d + 1, Point::new_weak(x - 1, y, side_len)),
            Self(d + 1, Point::new_weak(x + 1, y, side_len)),
            Self(d + 1, Point::new_weak(x, y - 1, side_len)),
            Self(d + 1, Point::new_weak(x, y + 1, side_len)),
        ]
    }
}

/*
    RoomGraph and solution

    - Dijkstra to find all shortest paths which make progress through the grid:
        from LHS (APSP) and from arbitrary point (SSSP)
    - Memoize recursive calls
*/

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
        println!("find_all_paths_lhs {} {}", room_id, recursion_height);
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
        fn good_path(dp: &&DistPoint) -> bool {
            dp.1.y >= 0
        }

        let g = self.grid_size;
        let sub_g = self.grid_size.pow(recursion_height);

        if recursion_height == 0 {
            let sub_x = self.grid_size / 2;
            let sub_y = 0;
            let p0 = Point::new_strict(sub_x, sub_y, g);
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
            let local_p = Point::new_strict(local_x, 0, g);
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
}

impl RoomGraph {
    /// Input: room ID, recursion depth, point on one of the 4 sides
    /// Output: List of shortest paths that go to any point just
    /// outside the grid.
    pub fn find_all_paths_from(
        &mut self,
        room_id: RoomId,
        recursion_height: RecursionHeight,
        point: Point,
    ) -> RecResult2 {
        println!(
            "find_all_paths_from {} {} {:?}",
            room_id, recursion_height, point
        );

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

        let g = self.grid_size;
        let sub_g = self.grid_size.pow(recursion_height);
        let big_g = g * sub_g;

        // Dijkstra

        let mut visited = HashSet::new();
        let mut to_visit = BinaryHeap::new();
        let mut results = Vec::new();
        to_visit.push(DistPoint(0, point));
        while let Some(dp) = to_visit.pop() {
            println!("Dijkstra visiting {:?}", dp);
            if visited.contains(&dp.1) {
                continue;
            }
            visited.insert(dp.1);

            if dp.1.is_boundary(big_g) {
                results.push(dp);
                continue;
            }

            let DistPoint(dist_p, p) = dp;
            let (local_p, sub_p) = p.split(g, sub_g);
            let sub_room = self.rooms[&room_id].recursive[local_p];
            for &d_subq in self
                .find_all_paths_from(sub_room, recursion_height - 1, sub_p)
                .iter()
            {
                let DistPoint(dist_q, sub_q) = d_subq;
                let d = dist_p + dist_q;
                let q = local_p.join(sub_q, g, sub_g);
                to_visit.push(DistPoint(d, q))
            }
        }

        Rc::new(results)
    }

    fn find_all_paths_from_base(
        &self,
        room_id: RoomId,
        point: Point,
    ) -> RecResult2 {
        let g = self.grid_size;

        // BFS
        let mut visited = HashSet::new();
        let mut to_visit = VecDeque::new();
        let mut results = Vec::new();
        to_visit.push_back(DistPoint(0, point));
        while let Some(dp) = to_visit.pop_front() {
            println!("BFS visiting {:?}", dp);
            if visited.contains(&dp.1) {
                continue;
            }
            visited.insert(dp.1);

            if dp.1.is_boundary(g) {
                results.push(dp);
                continue;
            }

            if self.rooms[&room_id].mundane[dp.1] {
                continue;
            }

            to_visit.extend(dp.neighbors(g));
        }

        Rc::new(results)
    }
}

/*
    Solution entrypoint
*/

const START_RECURSION_HEIGHT: RecursionHeight = 9;
const START_ROOM: char = 'T';

pub fn solve_part1(rooms: &mut RoomGraph) -> usize {
    let answers = rooms.find_all_paths_lhs(START_ROOM, START_RECURSION_HEIGHT);

    println!("{:?}", answers);

    let big_g = rooms.grid_size.pow(START_RECURSION_HEIGHT + 1) as Pos;
    let answers: Vec<_> = answers
        .values()
        .flat_map(|v| v.iter())
        .filter(|dp| dp.1.y == big_g)
        .collect();
    debug_assert_eq!(answers.len(), 1);

    // subtract one for distance off side of grid
    answers[0].0 - 1
}

pub fn solve_part2() -> usize {
    todo!()
}

pub fn main() {
    let rooms = parse_input();
    let mut rooms = RoomGraph::new(rooms);

    // println!("{:?}", rooms);

    println!("Part 1 answer: {}", solve_part1(&mut rooms));
    // println!("Part 2 answer: {}", solve_part2());
}
