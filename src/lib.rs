use console::Term;

use crate::{
    cli::{
        Action, close_colors, close_columns, get_board_color, is_over, menu, next_move,
        next_random_move, print_game,
    },
    game::Game,
};

mod cli;
pub mod game;

pub fn play_game(depth: u8) {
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
                    Action::NextMove => next_move(&mut game, &term, depth),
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

pub fn simulate_solo_game(depth: u8) {
    let mut game = Game::new(&game::Color::Rainbow);
    let mut rng = rand::rng();
    for move_num in 1..=30 {
        print_game(&game);
        println!("move number = {}", move_num);
        next_random_move(&mut game, depth, &mut rng);
    }
}

pub fn bench_solo_game(depth: u8) {
    let mut rng = rand::rng();
    let mut sum = 0.;
    let mut worst = 100;
    let mut best = -100;
    for i in 1..usize::MAX {
        let mut game = Game::new(&game::Color::Rainbow);
        for _ in 0..30 {
            next_random_move(&mut game, depth, &mut rng);
        }
        let all_points = game.all_points();
        sum += all_points as f64;
        worst = all_points.min(worst);
        best = all_points.max(best);
        println!(
            "average = {}, best = {}, worst = {}",
            sum / i as f64,
            best,
            worst
        );
    }
}
