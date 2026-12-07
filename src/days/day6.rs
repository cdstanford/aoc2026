//!
//! Day 6
//!

use crate::util;

use std::collections::{HashMap, VecDeque};

type LightId = u16;

fn parse_input() -> Vec<(LightId, LightId)> {
    let mut edges = Vec::new();
    for line in util::get_input_lines("input/day6.txt") {
        let (head, tail) = line.split_once('-').expect("parse failed");
        let h = head.parse().expect("parse failed");
        for t in tail.split(',') {
            let t = t.parse().expect("parse failed");
            edges.push((h, t));
        }
    }
    edges
}

#[derive(Debug, Clone, Default)]
pub struct Graph {
    edges: HashMap<LightId, Vec<LightId>>,
}

impl Graph {
    pub fn new() -> Self {
        Default::default()
    }

    pub fn get_mut(&mut self, u: LightId) -> &mut Vec<LightId> {
        self.edges.entry(u).or_default()
    }

    pub fn get_expect(&self, u: LightId) -> &[LightId] {
        self.edges.get(&u).expect("get: Light ID not found")
    }

    pub fn add(&mut self, u: LightId, v: LightId) {
        debug_assert!(u != v);
        self.get_mut(u).push(v);
        self.get_mut(v).push(u);
    }

    // pub fn is_corner_piece(&self, u: LightId) -> bool {
    //     self.get_expect(u).len() == 2
    // }

    // pub fn is_edge_piece(&self, u: LightId) -> bool {
    //     self.get_expect(u).len() == 3
    // }

    pub fn find_distances(&self) -> (HashMap<LightId, usize>, usize) {
        let edge_pieces = self
            .edges
            .iter()
            .filter(|(_key, val)| val.len() <= 3)
            .map(|(key, _val)| (key, 0));
        // node, distance
        // BFS
        let mut to_visit = edge_pieces.collect::<VecDeque<_>>();
        let mut distances = HashMap::<LightId, usize>::new();
        let mut max_distance = 0;
        while let Some((&src, dist)) = to_visit.pop_front() {
            if distances.contains_key(&src) {
                // visited
                continue;
            }
            max_distance = std::cmp::max(dist, max_distance);
            distances.insert(src, dist);
            for dest in self.get_expect(src) {
                to_visit.push_back((dest, dist + 1))
            }
        }
        (distances, max_distance)
    }

    pub fn max_distance_vertices(&self) -> Vec<LightId> {
        let (dists, max_distance) = self.find_distances();
        dists
            .iter()
            .filter(|(_src, dist)| **dist == max_distance)
            .map(|(src, _dist)| *src)
            .collect()
    }
}

pub fn solve_part1(input: &[(LightId, LightId)]) -> LightId {
    let mut graph = Graph::new();
    for (u, v) in input {
        graph.add(*u, *v);
    }
    let v = graph.max_distance_vertices();
    debug_assert_eq!(v.len(), 1);
    v[0]
}

pub fn solve_part2(_input: &[(LightId, LightId)]) -> usize {
    todo!()
}

pub fn main() {
    let input = parse_input();

    println!("Part 1 answer: {}", solve_part1(&input));
    // println!("Part 2 answer: {}", solve_part2());
}
