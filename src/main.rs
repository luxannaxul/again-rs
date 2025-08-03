use cli::{get_all_dice_combinations, print_game};
use console::Term;
use game::Game;

use crate::game::Color;

mod cli;
mod game;
mod predefined_fields;
#[cfg(test)]
mod predefined_fields_tests;

fn main() {
    let mut game = Game::new(Color::Rainbow);
    play_game(&mut game);
}

fn play_game(game: &mut Game) {
    let term = Term::stdout();
    while !game.is_over() {
        print_game(game);
        let all_dice_combinations = get_all_dice_combinations(&term);
        dbg!(all_dice_combinations);
        return;
    }
}
