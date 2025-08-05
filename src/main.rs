use cli::{get_dices, get_usable_dices, menu, print_game};
use console::Term;
use game::Game;

use crate::{
    cli::{Action, is_correct, show_move},
    game::{Color, Move, Position},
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
    }
}

fn next_move(game: &mut Game, term: &Term) {
    let dices = get_dices(&term);
    if !is_correct(&term) {
        return;
    }
    let usable_dices = get_usable_dices(dices.clone(), game);
    let usable_dices = dbg!(usable_dices);
    Term::read_line(&term).unwrap();
    if usable_dices.len() == 0 {
        // no usable dice roll exist
        Term::read_line(&term).unwrap();
        return;
    }
    let pos = &vec![Position::new_usize(0, 3), Position::new_usize(0, 4)];
    show_move(&Move::new(&game, pos), &term);
}
