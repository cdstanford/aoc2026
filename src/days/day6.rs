//!
//! Day 6
//!

use crate::util;

use std::{
    collections::{HashMap, HashSet, VecDeque},
    iter,
};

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

    fn find_distances_core(
        &self,
        sources: impl Iterator<Item = LightId>,
    ) -> (HashMap<LightId, usize>, usize) {
        let mut to_visit = sources.map(|k| (k, 0)).collect::<VecDeque<_>>();
        let mut distances = HashMap::<LightId, usize>::new();
        let mut max_distance = 0;
        while let Some((src, dist)) = to_visit.pop_front() {
            if distances.contains_key(&src) {
                // visited
                continue;
            }
            max_distance = std::cmp::max(dist, max_distance);
            distances.insert(src, dist);
            for dest in self.get_expect(src) {
                to_visit.push_back((*dest, dist + 1))
            }
        }
        // println!("{:?}, {:?}", distances, max_distance);
        (distances, max_distance)
    }

    pub fn find_distances(&self) -> (HashMap<LightId, usize>, usize) {
        let edge_pieces = self
            .edges
            .iter()
            .filter(|(_key, val)| val.len() <= 3)
            .map(|(key, _val)| *key);

        self.find_distances_core(edge_pieces)
    }

    pub fn max_distance_vertices(&self) -> Vec<LightId> {
        let (dists, max_distance) = self.find_distances();
        dists
            .iter()
            .filter(|(_src, dist)| **dist == max_distance)
            .map(|(src, _dist)| *src)
            .collect()
    }

    pub fn dist(&self, u: LightId, v: LightId) -> usize {
        // This is a bit wasteful (we compute all distances, then throw away)
        let start = iter::once(u);
        let (dist_map, _) = self.find_distances_core(start);
        dist_map.get(&v).copied().expect("not found")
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

fn manhattan_dist((x1, y1): (isize, isize), (x2, y2): (isize, isize)) -> usize {
    x1.abs_diff(x2) + y1.abs_diff(y2)
}

pub fn solve_part2(
    input: &[(LightId, LightId)],
) -> impl Iterator<Item = (isize, isize)> {
    // Manhattan distance triangulation solution :-)
    // This is not guaranteed to work.
    // It gives a set of results, we then try all of them.

    // Graph
    let mut graph = Graph::new();
    for (u, v) in input {
        graph.add(*u, *v);
    }

    // // Problem parameters
    // let (light1, x1, y1) = (1, 1, 2);
    // let (light2, x2, y2) = (2, 3, 3);
    // let (light3, x3, y3) = (3, 1, 1);
    // let target: LightId = 4;
    let (light1, x1, y1) = (1, 47, 30);
    let (light2, x2, y2) = (2, 29, 59);
    let (light3, x3, y3) = (3, 56, 35);
    let target: LightId = 2026;

    let dist1 = graph.dist(light1, target);
    let dist2 = graph.dist(light2, target);
    let dist3 = graph.dist(light3, target);

    // locate point
    let mut results = Vec::new();
    for dx in 0..=(dist1 as isize) {
        let dy = (dist1 as isize) - dx;
        for (dx, dy) in [(dx, dy), (-dx, dy), (dx, -dy), (-dx, -dy)] {
            let x = x1 + dx;
            let y = y1 + dy;
            debug_assert_eq!(manhattan_dist((x, y), (x1, y1)), dist1);
            if manhattan_dist((x, y), (x2, y2)) == dist2
                && manhattan_dist((x, y), (x3, y3)) == dist3
            {
                results.push((x, y));
            }
        }
    }

    // Dedup
    let results: HashSet<_> = results.into_iter().collect();
    let results: Vec<_> = results.into_iter().collect();

    // println!("Possible results: {:?}", results);

    results.into_iter()
}

pub fn main() {
    let input = parse_input();

    let mid = solve_part1(&input);
    println!("Part 1 answer: {mid}");
    for (x, y) in solve_part2(&input) {
        println!("Part 2 possible answer: {x}, {y}");
    }
}
