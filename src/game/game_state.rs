use std::vec;
use std::cmp::min;

use rand::random_bool;

pub struct GameState {
    pub size: usize,
    pub state: Vec<Vec<bool>>,
    next_state: Vec<Vec<bool>>
}

impl GameState {
    pub fn new(size: usize) -> Self {
        let initial_state = Self::initialise_random_state(size);

        GameState {
            size: size,
            state: initial_state,
            next_state: vec![vec![false; size]; size]
        }
    }

    fn initialise_random_state(size: usize) -> Vec<Vec<bool>> {
        return (0..size)
            .map(|_| (0..size).map(|_| random_bool(0.5)).collect())
            .collect();
    }

    pub fn update_state(&mut self) {
        for i in 0..self.size {
            for j in 0..self.size {
                let live_neighbours = self.count_live_neighbours(i, j);
                self.next_state[i][j] = self.get_next_cell_state(self.state[i][j], live_neighbours)
            }
        }

        std::mem::swap(&mut self.state, &mut self.next_state);
    }

    fn count_live_neighbours(&self, x: usize, y: usize) -> u8 {
        let mut count: u8 = 0;
        for i in x.saturating_sub(1)..min(self.size, x + 2) {
            for j in y.saturating_sub(1)..min(self.size, y + 2) {
                if !(i == x && j == y) {
                    count += self.state[i][j] as u8; 
                }
            }
        }

        count
    }

    fn get_next_cell_state(&self, alive: bool, live_neighbours: u8) -> bool {
        match (alive, live_neighbours) {
            (true, 2) | (true, 3) => true,
            (false, 3) => true,
            _ => false,
        }
    }

}