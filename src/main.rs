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
    let mut dos = 0;
    let mut max_dos = 0;
    let term = Term::stdout();
    while !game.is_over() {
        print_game(&game);
        if let Some(action) = menu(&term) {
            match action {
                Action::NextMove => {
                    next_move(&mut game, &term);
                    dos += 1;
                }
                Action::CloseColumns => {
                    close_columns(&mut game, &term);
                    dos += 1;
                }
                Action::CloseColors => {
                    close_colors(game, &term);
                    dos += 1;
                }
                Action::Undo => {
                    if dos > 0 {
                        game.undo();
                        dos -= 1;
                    }
                }
                Action::Redo => {
                    if dos < max_dos {
                        game.redo();
                        dos += 1;
                    }
                }
            }
        }
        if dos > max_dos {
            max_dos = dos;
        }
    }
    print_game(game);
}

fn next_move(game: &mut Game, term: &Term) {
    let dices = get_dices(&term);
    if dices.is_empty() || !is_correct(&term) {
        return;
    }
    let usable_dices = get_usable_dices(&dices, game);

    if usable_dices.len() == 0 {
        Term::read_char(&term).unwrap();
        return;
    }
    let moves = Move::from_dices(game, &usable_dices);
    let best_move = Move::best_move(game, moves);
    show_move(game, &best_move);
    Term::read_char(&term).unwrap();
    game.make_move(&best_move);
}
