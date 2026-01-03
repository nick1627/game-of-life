// This module represents the view of the current game state.
// It is responsible for rendering the game state to the console.

pub struct GameView;
impl GameView {
    pub fn render(&self, state: &Vec<Vec<bool>>) {
        clearscreen::clear().unwrap();
        for row in state {
            for cell in row {
                if *cell {
                    print!("██");
                } else {
                    print!("  ");
                }
            }
            println!();
        }
    }
}