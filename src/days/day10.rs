//!
//! Day 10
//!

use std::collections::{HashSet, VecDeque};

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
}

fn solve_maze(maze: Maze) -> usize {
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

pub fn solve_part1() -> usize {
    util::get_input_char_blocks_parsed("input/day10.txt")
        .map(Maze::new)
        .map(solve_maze)
        .product()
}

pub fn solve_part2() -> usize {
    todo!()
}

pub fn main() {
    println!("Part 1 answer: {}", solve_part1());
    // println!("Part 2 answer: {}", solve_part2());
}
