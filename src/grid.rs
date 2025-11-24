use std::{
    collections::{HashMap, HashSet, VecDeque},
    fmt::{self, Display},
};

use wasm_bindgen::prelude::*;

#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd)]
pub struct Coord {
    x: usize,
    y: usize,
}

impl Display for Coord {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "({}, {})", self.x, self.y)
    }
}

pub fn get_neighbors(coord: &Coord, walkable: &Vec<Vec<bool>>) -> Vec<Coord> {
    let mut neighbors = Vec::new();
    let deltas: [(i8, i8); 4] = [(-1, 0), (1, 0), (0, -1), (0, 1)];

    // Check each possible direction
    for (dx, dy) in deltas {
        let new_x = coord.x as i8 + dx;
        let new_y = coord.y as i8 + dy;
        // Ensure the new coordinates are within grid bounds
        if new_x >= 0
            && new_x < walkable[0].len() as i8
            && new_y >= 0
            && new_y < walkable.len() as i8
        {
            if !walkable[new_y as usize][new_x as usize] {
                continue; // Skip non-walkable cells
            }
            neighbors.push(Coord {
                x: new_x as usize,
                y: new_y as usize,
            });
        }
    }
    neighbors
}

#[wasm_bindgen]
pub fn bfs(
    grid: Vec<u8>,
    width: usize,
    height: usize,
    start_x: usize,
    start_y: usize,
    goal_x: usize,
    goal_y: usize,
) -> Vec<usize> {
    // 1. Convert flat grid to 2D
    // 2. Create Coord structs for start and goal
    // 3. Call your existing bfs()
    // 4. Flatten the result

    let coord_grid = unflatten_grid(grid, width, height);
    let path = bfs_internal(
        &coord_grid,
        Coord {
            x: start_x,
            y: start_y,
        },
        Coord {
            x: goal_x,
            y: goal_y,
        },
    );
    return flatten_path(path);
}

fn unflatten_grid(flat: Vec<u8>, width: usize, height: usize) -> Vec<Vec<bool>> {
    let mut grid = Vec::new();

    for y in 0..height {
        let mut row = Vec::new();
        for x in 0..width {
            row.push(flat[y * width + x] != 0); // More concise
        }
        grid.push(row);
    }

    grid
}

fn flatten_path(path: Option<Vec<Coord>>) -> Vec<usize> {
    match path {
        Some(p) => {
            let mut flatten_path: Vec<usize> = Vec::new();
            for c in p {
                flatten_path.push(c.x);
                flatten_path.push(c.y);
            }
            flatten_path
        }
        None => vec![],
    }
}

/*
BFS idea — treat each grid cell as a node.
Start from a, explore all neighbours at distance 1, then distance 2, etc., until you hit b.
  BFS guarantees the shortest path in an unweighted grid.
to visit — use a FIFO queue to store cells to expand next.
    Visited — mark cells as visited when enqueued to avoid repeats.
    Parent pointers — store for each visited cell the previous cell that led to it;
        after reaching b follow parents back to a to reconstruct the path.
    Neighbour rules & checks — for each cell, generate neighbors (e.g. up/down/left/right), skip those out of bounds or blocked or already visited. */
pub fn bfs_internal(grid: &Vec<Vec<bool>>, start: Coord, goal: Coord) -> Option<Vec<Coord>> {
    let mut to_visit: VecDeque<Coord> = VecDeque::new();
    let mut visited: HashSet<Coord> = HashSet::new();
    let mut came_from: HashMap<Coord, Coord> = HashMap::new();

    to_visit.push_back(start);

    while !to_visit.is_empty() {
        let current = to_visit.pop_front().unwrap();
        if current == goal {
            let mut path: Vec<Coord> = Vec::new();
            let mut inter = current;
            path.push(inter);
            loop {
                let prev = came_from.get(&inter);
                match prev {
                    Some(p) => {
                        inter = *p;
                        path.push(inter);
                    }
                    None => break,
                }
            }
            path.reverse();

            return Some(path);
        }

        let neighbors = get_neighbors(&current, grid);
        for n in neighbors {
            if !visited.contains(&n) && !came_from.contains_key(&n) {
                to_visit.push_back(n);
                came_from.insert(n, current);
            }
        }

        visited.insert(current);
    }

    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_straight_line_path() {
        // Simple 1x5 corridor
        let grid = vec![vec![true, true, true, true, true]];

        let start = Coord { x: 0, y: 0 };
        let goal = Coord { x: 4, y: 0 };

        let path = bfs_internal(&grid, start, goal);
        assert!(path.is_some());
        assert_eq!(path.unwrap().len(), 5); // start + 4 moves
    }

    #[test]
    fn test_no_path_exists() {
        // Wall blocking the path
        let grid = vec![
            vec![true, true, false],
            vec![true, true, false],
            vec![true, true, true],
        ];

        let start = Coord { x: 0, y: 0 };
        let goal = Coord { x: 2, y: 0 };

        let path = bfs_internal(&grid, start, goal);
        assert!(path.is_none());
    }

    #[test]
    fn test_path_around_obstacle() {
        // Need to go around a wall
        let grid = vec![
            vec![true, true, true],
            vec![true, false, true],
            vec![true, true, true],
        ];

        let start = Coord { x: 0, y: 0 };
        let goal = Coord { x: 2, y: 2 };

        let path = bfs_internal(&grid, start, goal);
        assert!(path.is_some());
        let path = path.unwrap();

        // Path should not include the blocked cell (1,1)
        assert!(!path.contains(&Coord { x: 1, y: 1 }));
    }

    #[test]
    fn test_start_equals_goal() {
        let grid = vec![vec![true, true], vec![true, true]];

        let start = Coord { x: 0, y: 0 };
        let goal = Coord { x: 0, y: 0 };

        let path = bfs_internal(&grid, start, goal);
        assert!(path.is_some());
        assert_eq!(path.unwrap().len(), 1); // Just the start/goal position
    }

    #[test]
    fn test_larger_grid() {
        // 5x5 grid with obstacles
        let grid = vec![
            vec![true, true, true, true, true],
            vec![true, false, false, false, true],
            vec![true, true, true, false, true],
            vec![false, false, true, false, true],
            vec![true, true, true, true, true],
        ];

        let start = Coord { x: 0, y: 0 };
        let goal = Coord { x: 4, y: 4 };

        let path = bfs_internal(&grid, start, goal);
        assert!(path.is_some());
    }

    #[test]
    fn test_flatten_path_none() {
        let result = flatten_path(None);
        assert_eq!(result, vec![]);
    }

    #[test]
    fn test_flatten_path_single_coord() {
        let path = Some(vec![Coord { x: 5, y: 3 }]);
        let result = flatten_path(path);
        assert_eq!(result, vec![5, 3]);
    }

    #[test]
    fn test_flatten_path_multiple_coords() {
        let path = Some(vec![
            Coord { x: 0, y: 0 },
            Coord { x: 1, y: 0 },
            Coord { x: 1, y: 1 },
            Coord { x: 2, y: 1 },
        ]);
        let result = flatten_path(path);
        assert_eq!(result, vec![0, 0, 1, 0, 1, 1, 2, 1]);
    }

    #[test]
    fn test_flatten_path_empty_path() {
        let path = Some(vec![]);
        let result = flatten_path(path);
        assert_eq!(result, vec![]);
    }

    #[test]
    fn test_unflatten_grid_simple() {
        let flat = vec![1, 1, 1];
        let grid = unflatten_grid(flat, 3, 1);

        assert_eq!(grid.len(), 1); // 1 row
        assert_eq!(grid[0].len(), 3); // 3 columns
        assert_eq!(grid[0], vec![true, true, true]);
    }

    #[test]
    fn test_unflatten_grid_2x2() {
        // Grid:
        // 1 0
        // 0 1
        let flat = vec![1, 0, 0, 1];
        let grid = unflatten_grid(flat, 2, 2);

        assert_eq!(grid, vec![vec![true, false], vec![false, true],]);
    }

    #[test]
    fn test_unflatten_grid_3x2() {
        // Grid (3 cols x 2 rows):
        // 1 1 0
        // 0 1 1
        let flat = vec![1, 1, 0, 0, 1, 1];
        let grid = unflatten_grid(flat, 3, 2);

        assert_eq!(
            grid,
            vec![vec![true, true, false], vec![false, true, true],]
        );
    }

    #[test]
    fn test_unflatten_grid_all_blocked() {
        let flat = vec![0, 0, 0, 0];
        let grid = unflatten_grid(flat, 2, 2);

        assert_eq!(grid, vec![vec![false, false], vec![false, false],]);
    }
}
