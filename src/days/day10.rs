//!
//! Day 10
//!

use std::{
    cmp::Ordering,
    collections::{BinaryHeap, HashSet, VecDeque},
};

use crate::util;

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
pub struct Maze(Vec<Vec<Tile>>);

impl Maze {
    pub fn new(tiles: Vec<Vec<Tile>>) -> Self {
        Self(tiles)
    }

    pub fn tiles<F>(&self, f: F) -> impl Iterator<Item = (usize, usize, Tile)>
    where
        F: Fn(Tile) -> bool + Clone + 'static,
    {
        self.0.iter().enumerate().flat_map(move |(i, row)| {
            let f = f.clone();
            row.iter()
                .enumerate()
                .filter(move |(_j, tile)| f(**tile))
                .map(move |(j, tile)| (i, j, *tile))
        })
    }

    pub fn dist_to<F1, F2>(
        &self,
        src_i: usize,
        src_j: usize,
        barrier_fun: F1,
        dest_fun: F2,
    ) -> Option<usize>
    where
        F1: Fn(Tile) -> bool + Clone + 'static,
        F2: Fn(Tile) -> bool + Clone + 'static,
    {
        // BFS
        let mut visited = HashSet::new();
        let mut to_visit = VecDeque::new();
        to_visit.push_back((src_i, src_j, 0));
        while let Some((i, j, d)) = to_visit.pop_front() {
            // skip already visited
            if visited.contains(&(i, j)) {
                continue;
            }
            let tile = self.0[i][j];

            // skip barriers, check destination
            if barrier_fun(tile) {
                continue;
            }
            if dest_fun(tile) {
                return Some(d);
            }
            visited.insert((i, j));

            // push neighbors
            to_visit.push_back((i - 1, j, d + 1));
            to_visit.push_back((i + 1, j, d + 1));
            to_visit.push_back((i, j - 1, d + 1));
            to_visit.push_back((i, j + 1, d + 1));
        }
        // No route found
        None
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
        todo!()
        // if (self.barrier_fun)(self.0[i2][j2]) { (i1, j1) } else { (i2, j2) }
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
    let robot_tiles = maze.tiles(|t| matches!(t, Tile::Robot));
    for (i1, j1, _t1) in robot_tiles {
        let is_barrier = |t2| matches!(t2, Tile::Barrier);
        let is_shelter = |t2| matches!(t2, Tile::Shelter);
        dist += maze
            .dist_to(i1, j1, is_barrier, is_shelter)
            .expect("failed to solve maze");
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
    pub fn from_tiles(robots: Vec<(usize, usize)>, maze: &Maze) -> Self {
        todo!()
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
        let robots_up =
            self.robots.iter().map(|&(i, j)| maze.go_up(i, j)).collect();
        let robots_down =
            self.robots.iter().map(|&(i, j)| maze.go_down(i, j)).collect();
        let robots_left =
            self.robots.iter().map(|&(i, j)| maze.go_left(i, j)).collect();
        let robots_right =
            self.robots.iter().map(|&(i, j)| maze.go_right(i, j)).collect();
        let node_up = Self::from_tiles(robots_up, maze);
        let node_down = Self::from_tiles(robots_down, maze);
        let node_left = Self::from_tiles(robots_left, maze);
        let node_right = Self::from_tiles(robots_right, maze);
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
    let source_tiles = maze
        .tiles(|t| matches!(t, Tile::Robot))
        .map(|(i, j, _t)| (i, j))
        .collect();

    // A* search
    let mut visited = HashSet::new();
    let mut to_visit = BinaryHeap::new();

    to_visit.push(SearchNode::from_tiles(source_tiles, maze));

    while let Some(node) = to_visit.pop() {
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
