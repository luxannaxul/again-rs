use cli::{get_dices, get_usable_dices, menu, print_game};
use console::Term;
use game::Game;

use crate::{
    cli::{Action, is_correct},
    game::Color,
};

mod cli;
mod game;
mod predefined_fields;
#[cfg(test)]
mod predefined_fields_tests;

fn main() {
    let mut game = Game::new(Color::Rainbow);
    play_game(&mut game);
}

fn play_game(mut game: &mut Game) {
    let term = Term::stdout();
    while !game.is_over() {
        print_game(game);
        match menu(&term) {
            Action::Exit => {
                if !is_correct(&term) {
                    continue;
                }
                return;
            }
            Action::NextMove => next_move(&mut game, &term),
            Action::CloseColumns => unimplemented!(),
            Action::CloseColors => unimplemented!(),
        }
        return;
    }
}

fn next_move(game: &mut Game, term: &Term) {
    let dices = get_dices(&term);
    if !is_correct(&term) {
        return;
    }
    let usable_dices = get_usable_dices(dices.clone(), game);
    let usable_dices = dbg!(usable_dices);
    if usable_dices.len() == 0 {
        Term::read_line(&term).unwrap();
        return;
    }
}
