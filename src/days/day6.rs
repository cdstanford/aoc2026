//!
//! Day 6:
//! Reconstructing the grid of lights
//!
//! Z3: Solution attempted/failed (now deleted)
//!
//! New solution based on Manhattan triangulation.
//!

use crate::util;

use std::{
    collections::{HashMap, VecDeque},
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

    pub fn corners(&self) -> impl Iterator<Item = LightId> {
        self.edges
            .iter()
            .filter(|(_key, val)| val.len() <= 2)
            .map(|(key, _val)| *key)
    }

    pub fn edges_corners(&self) -> impl Iterator<Item = LightId> {
        self.edges
            .iter()
            .filter(|(_key, val)| val.len() <= 3)
            .map(|(key, _val)| *key)
    }

    pub fn find_distances(&self) -> (HashMap<LightId, usize>, usize) {
        self.find_distances_core(self.edges_corners())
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

/*
    Part 2:
    Manhattan distance triangulation solution :-)
*/

// Type for 2D coordinates
type Pos = isize;

fn manhattan_dist((x1, y1): (Pos, Pos), (x2, y2): (Pos, Pos)) -> usize {
    x1.abs_diff(x2) + y1.abs_diff(y2)
}

pub fn solve_part2(input: &[(LightId, LightId)]) -> (Pos, Pos) {
    // FIXED: Now guaranteed to work and finds a single solution.
    // - Uses manhattan distance to find top-left and top-right corners
    // - Then use distance from those two corners to find the two lights.
    // - Third point is unnecessary.

    // Graph
    let mut graph = Graph::new();
    for (u, v) in input {
        graph.add(*u, *v);
    }

    // Toy problem parameters
    // let (light1, x1, y1) = (1, 11, 20);
    // let (light2, x2, y2) = (2, 10, 22);
    // let (light3, x3, y3) = (2, 12, 20);
    // let target: LightId = 7;

    // Real problem parameters
    let (light1, x1, y1) = (1, 47, 30);
    let (light2, x2, y2) = (2, 29, 59);
    // Unneeded:
    // let (light3, x3, y3) = (3, 56, 35);
    // alt.:
    // let (light1, x1, y1) = (3, 56, 35);
    // let (light2, x2, y2) = (3, 56, 35);
    let target: LightId = 2026;

    /*
        Step 1: Use lights 1 and 2 to find corners.
    */
    let (top_left, top_right) = {
        let mut top_left = None;
        let mut top_right = None;
        // Useful parameters
        // Side lengths of the rectangle between lights 1 and 2
        let sx: Pos = x1 - x2;
        let sy: Pos = y2 - y1;
        for corner in graph.corners() {
            let dist1 = graph.dist(light1, corner) as Pos;
            let dist2 = graph.dist(light2, corner) as Pos;
            if dist1 - dist2 == sx + sy {
                debug_assert!(top_left.is_none());
                top_left = Some(corner);
            } else if dist1 - dist2 == sy - sx {
                debug_assert!(top_right.is_none());
                top_right = Some(corner);
            }
        }
        let top_left = top_left.expect("corner not found");
        let top_right = top_right.expect("corner not found");

        (top_left, top_right)
    };

    // Big square side length
    let s = graph.dist(top_left, top_right) as Pos;

    /*
        Step 2: Find coordinates of top corners

        To find top-left and top-right:
            (dx_left, dy and dx_right, dy from light 2)
        Side length of square: s = d_l + d_r - 2h
        dy = (d_l + d_r - s) // 2
        dx = d_l - h
        dy = d_r - h

        Top corners:
        (x_l, y_t) and (x_r, y_t)
        y_b = y_t - s
    */

    let (x_l, x_r, y_t, y_b) = {
        let dist_l = graph.dist(light2, top_left) as Pos;
        let dist_r = graph.dist(light2, top_right) as Pos;
        debug_assert_eq!((dist_l + dist_r - s) % 2, 0);
        debug_assert!(dist_l + dist_r >= s);
        debug_assert!(dist_l <= dist_r + s);
        debug_assert!(dist_r <= dist_l + s);
        let h = (dist_l + dist_r - s) / 2;
        (x2 - (dist_l - h), x2 + (dist_r - h), y2 + h, y2 + h - s)
    };

    /*
        Step 3: Locate point using dist to corners
    */

    let dist_l = graph.dist(top_left, target);
    let dist_r = graph.dist(top_right, target);

    // locate point
    let mut results = Vec::new();
    for x in x_l..=x_r {
        for y in y_b..=y_t {
            if manhattan_dist((x, y), (x_l, y_t)) == dist_l
                && manhattan_dist((x, y), (x_r, y_t)) == dist_r
            {
                results.push((x, y));
            }
        }
    }

    debug_assert_eq!(results.len(), 1);

    results[0]
}

pub fn main() {
    let input = parse_input();

    let mid = solve_part1(&input);
    println!("Part 1 answer: {mid}");
    let (x, y) = solve_part2(&input);
    println!("Part 2 answer: {x},{y}");
}
