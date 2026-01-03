
mod game;

use game::Game;

fn main() {
    let mut game = Game::new(50);
    game.play();
}
