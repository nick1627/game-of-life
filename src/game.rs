// This module ties together the game state and game view.

mod game_state;
mod game_view;

use game_state::GameState;
use game_view::GameView;
use std::thread;
use std::time::Duration;

pub struct Game {
    pub state: GameState,
}

impl Game {
    pub fn new (size: usize) -> Self {
        let state = GameState::new(size);

        Game {
            state,
        }
    }

    pub fn play(&mut self) {
        loop {
            GameView.render(&self.state.state);
            self.state.update_state();
            thread::sleep(Duration::from_millis(100));
        }
    }
}