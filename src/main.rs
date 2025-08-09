use console::Term;

use crate::{
    cli::{
        Action, close_colors, close_columns, get_board_color, is_over, menu, next_move, print_game,
    },
    game::Game,
};

mod cli;
mod game;
mod predefined_fields;
#[cfg(test)]
mod predefined_fields_tests;

fn main() {
    play_game();
}

fn play_game() {
    'play_game: loop {
        let term = Term::stdout();
        let board_color = get_board_color(&term);
        let mut game = Game::new(&board_color);
        loop {
            print_game(&game);
            if game.is_over() {
                if is_over(&term) {
                    return;
                } else {
                    game.undo();
                    continue;
                }
            }
            if let Some(action) = menu(&term) {
                match action {
                    Action::NextMove => next_move(&mut game, &term),
                    Action::CloseColumns => close_columns(&mut game, &term),
                    Action::CloseColors => close_colors(&mut game, &term),
                    Action::Undo => {
                        if game.get_state_len() == 1 {
                            continue 'play_game;
                        } else {
                            game.undo();
                        }
                    }
                }
            }
        }
    }
}
