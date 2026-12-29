//!
//! Day 10:
//! Simultaneous robot maze
//!

use crate::util;

use std::{
    cell::RefCell,
    cmp::Ordering,
    collections::{BinaryHeap, HashMap, HashSet, VecDeque},
};

#[derive(Debug, Clone, Copy)]
pub enum Tile {
    Barrier,
    Space,
    Robot,
    Shelter,
}

impl TryFrom<char> for Tile {
    type Error = String;
    fn try_from(c: char) -> Result<Self, String> {
        let x = match c {
            '#' => Self::Barrier,
            '.' => Self::Space,
            '@' => Self::Robot,
            'S' => Self::Shelter,
            _ => return Err("invalid char".to_string()),
        };
        Ok(x)
    }
}

#[derive(Debug, Clone)]
pub struct Maze {
    tiles: Vec<Vec<Tile>>,
    source_fun: fn(Tile) -> bool,
    barrier_fun: fn(Tile) -> bool,
    dest_fun: fn(Tile) -> bool,

    // distance cache:
    cache: RefCell<HashMap<(usize, usize), usize>>,
}

impl Maze {
    pub fn new(tiles: Vec<Vec<Tile>>) -> Self {
        let source_fun = |tile| matches!(tile, Tile::Robot);
        let barrier_fun = |tile| matches!(tile, Tile::Barrier);
        let dest_fun = |tile| matches!(tile, Tile::Shelter);
        let cache = RefCell::new(HashMap::new());
        Self { tiles, source_fun, barrier_fun, dest_fun, cache }
    }

    pub fn sources(&self) -> impl Iterator<Item = (usize, usize)> {
        self.tiles.iter().enumerate().flat_map(move |(i, row)| {
            let f = self.source_fun;
            row.iter()
                .enumerate()
                .filter(move |(_j, tile)| f(**tile))
                .map(move |(j, _tile)| (i, j))
        })
    }

    // Distance to destination
    pub fn dist_to_dest(&self, src_i: usize, src_j: usize) -> usize {
        // BFS
        let mut visited = HashSet::new();
        let mut to_visit = VecDeque::new();
        to_visit.push_back((src_i, src_j, 0));
        while let Some((i, j, d)) = to_visit.pop_front() {
            // skip already visited
            if visited.contains(&(i, j)) {
                continue;
            }
            let tile = self.tiles[i][j];

            // skip barriers, check destination
            if (self.barrier_fun)(tile) {
                continue;
            }
            if (self.dest_fun)(tile) {
                return d;
            }
            visited.insert((i, j));

            // push neighbors
            to_visit.push_back((i - 1, j, d + 1));
            to_visit.push_back((i + 1, j, d + 1));
            to_visit.push_back((i, j - 1, d + 1));
            to_visit.push_back((i, j + 1, d + 1));
        }
        // No route found
        panic!("Failed to solve maze from: {src_i}, {src_j}");
    }

    // Distance to destination - cached
    pub fn dist_to_dest_cached(&self, src_i: usize, src_j: usize) -> usize {
        let mut cache = self.cache.borrow_mut();
        *cache
            .entry((src_i, src_j))
            .or_insert_with(|| self.dist_to_dest(src_i, src_j))
    }

    /*
        Robot cardinal movement

        This is used only for part 2, we could
        re-use for part 1 if we wanted but it doesn't change
        the result in part 1.
    */

    fn go_else(
        &self,
        i1: usize,
        j1: usize,
        i2: usize,
        j2: usize,
    ) -> (usize, usize) {
        if (self.barrier_fun)(self.tiles[i2][j2]) { (i1, j1) } else { (i2, j2) }
    }
    pub fn go_up(&self, i: usize, j: usize) -> (usize, usize) {
        self.go_else(i, j, i - 1, j)
    }
    pub fn go_down(&self, i: usize, j: usize) -> (usize, usize) {
        self.go_else(i, j, i + 1, j)
    }
    pub fn go_left(&self, i: usize, j: usize) -> (usize, usize) {
        self.go_else(i, j, i, j - 1)
    }
    pub fn go_right(&self, i: usize, j: usize) -> (usize, usize) {
        self.go_else(i, j, i, j + 1)
    }
}

/*
    Part 1
*/

fn solve_maze_part1(maze: &Maze) -> usize {
    let mut dist = 0;
    for (i1, j1) in maze.sources() {
        dist += maze.dist_to_dest(i1, j1);
    }
    dist
}

pub fn solve_part1(mazes: &[Maze]) -> usize {
    mazes.iter().map(solve_maze_part1).product()
}

/*
    Part 2
*/

#[derive(Debug, Clone, Eq, PartialEq)]
struct SearchNode {
    robots: Vec<(usize, usize)>,
    dist: usize,
    heuristic: usize,
}

impl SearchNode {
    // constructor - calculates A* heuristic
    // this uses part 1 dist function
    pub fn from_tiles(
        robots: Vec<(usize, usize)>,
        dist: usize,
        maze: &Maze,
    ) -> Self {
        let heuristic = robots
            .iter()
            .map(|&(i, j)| maze.dist_to_dest_cached(i, j))
            .max()
            .expect("empty robot list");
        Self { robots, dist, heuristic }
    }

    // A-star priority
    pub fn priority(&self) -> usize {
        self.dist + self.heuristic
    }

    // Check if node is the solution
    pub fn is_solution(&self) -> bool {
        // Because we have already calculated heuristic - we can just check if
        // heuristic is 0
        self.heuristic == 0
    }

    // Check neighbors
    pub fn neighbors(&self, maze: &Maze) -> [SearchNode; 4] {
        let dist = self.dist + 1;
        let robots_up =
            self.robots.iter().map(|&(i, j)| maze.go_up(i, j)).collect();
        let robots_down =
            self.robots.iter().map(|&(i, j)| maze.go_down(i, j)).collect();
        let robots_left =
            self.robots.iter().map(|&(i, j)| maze.go_left(i, j)).collect();
        let robots_right =
            self.robots.iter().map(|&(i, j)| maze.go_right(i, j)).collect();
        let node_up = Self::from_tiles(robots_up, dist, maze);
        let node_down = Self::from_tiles(robots_down, dist, maze);
        let node_left = Self::from_tiles(robots_left, dist, maze);
        let node_right = Self::from_tiles(robots_right, dist, maze);
        [node_up, node_down, node_left, node_right]
    }
}

impl Ord for SearchNode {
    fn cmp(&self, other: &Self) -> Ordering {
        self.priority().cmp(&other.priority()).reverse()
    }
}

impl PartialOrd for SearchNode {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

fn solve_maze_part2(maze: &Maze) -> usize {
    let source_tiles = maze.sources().collect();

    // A* search
    let mut visited = HashSet::new();
    let mut to_visit = BinaryHeap::new();

    to_visit.push(SearchNode::from_tiles(source_tiles, 0, maze));

    // let mut i = 0;
    while let Some(node) = to_visit.pop() {
        // println!("visiting: {:?}", node);
        // println!("{}", node.priority());
        // println!(
        //     "visited: {} | visiting: dist: {}, heuristic: {}",
        //     i, node.dist, node.heuristic,
        // );

        if visited.contains(&node.robots) {
            continue;
        }
        if node.is_solution() {
            debug_assert_eq!(node.heuristic, 0);
            return node.dist;
        }
        for neighbor in node.neighbors(maze) {
            to_visit.push(neighbor);
        }
        visited.insert(node.robots);

        // i += 1;
    }

    // No route found
    eprintln!("No route found for maze: {:?}", maze);
    panic!("No route found");
}

pub fn solve_part2(mazes: &[Maze]) -> usize {
    mazes.iter().map(solve_maze_part2).product()
}

pub fn main() {
    let mazes: Vec<_> = util::get_input_char_blocks_parsed("input/day10.txt")
        .map(Maze::new)
        .collect();

    println!("Part 1 answer: {}", solve_part1(&mazes));
    println!("Part 2 answer: {}", solve_part2(&mazes));
}
