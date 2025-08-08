use std::time::Instant;

use console::Term;

use crate::{
    cli::{
        Action, close_colors, close_columns, get_dices, get_usable_dices, is_correct, menu,
        print_game, show_move,
    },
    game::{Color, Game, Move},
};

mod cli;
mod game;
mod predefined_fields;
#[cfg(test)]
mod predefined_fields_tests;

fn main() {
    // TODO search for Debug, delete all derive Debug
    // TODO search for dgb!, delete all dbg!
    // TODO search for DEBUG, delete all DEBUG
    // TODO search for TEST, delte all TEST
    let mut game = Game::new(Color::Rainbow);
    play_game(&mut game);
}

fn play_game(mut game: &mut Game) {
    let term = Term::stdout();
    while !game.is_over() {
        print_game(&game);
        if let Some(action) = menu(&term) {
            match action {
                Action::NextMove => next_move(&mut game, &term),
                Action::CloseColumns => close_columns(&mut game, &term),
                Action::CloseColors => close_colors(game, &term),
            }
        }
    }
    print_game(game);
}

fn next_move(game: &Game, term: &Term) {
    let dices = get_dices(&term);
    if dices.is_empty() || !is_correct(&term) {
        return;
    }
    let usable_dices = get_usable_dices(&dices, game);

    if usable_dices.len() == 0 {
        Term::read_line(&term).unwrap();
        return;
    }
    let start = Instant::now();
    let moves = Move::from_dices(game, &usable_dices);
    println!("{:?}", Instant::elapsed(&start));
    Term::read_line(&term).unwrap();

    for mv in &moves {
        show_move(&game, mv);
        Term::read_line(&term).unwrap();
    }
}
