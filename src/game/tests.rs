use std::collections::HashSet;

use crate::game::{
    ALL_DICE_ROLLS, COLORS, Color, DiceRoll, Game, Move, Position, correct, get_useable_dices,
};

const DEPTH: u8 = 4;

#[test]
fn game_state() {
    for board_color in COLORS.iter().filter(|color| color.is_valid_board_color()) {
        let game = Game::new(board_color);
        let correct = correct::Game::new(&color_to_correct(&board_color));
        assert_eq!(
            game.get_state()
                .closed_colors
                .iter()
                .map(|color| color_to_correct(color))
                .collect::<HashSet<correct::Color>>(),
            correct.get_state().closed_colors
        );
        assert_eq!(game.is_over(), correct.is_over());
        assert_eq!(game.get_state().rainbows, correct.get_state().rainbows);
    }
    assert_eq!(
        COLORS
            .iter()
            .filter(|color| color.is_valid_board_color())
            .map(|color| color_to_correct(color))
            .collect::<HashSet<correct::Color>>(),
        correct::COLORS
            .into_iter()
            .filter(|color| color.is_valid_board_color())
            .collect::<HashSet<correct::Color>>()
    )
}

#[test]
fn make_move() {
    for board_color in COLORS.iter().filter(|color| color.is_valid_board_color()) {
        let mut game = Game::new(board_color);
        let mut correct = correct::Game::new(&color_to_correct(&board_color));
        fields_equal(&game, &correct);
        let useable_dices = get_useable_dices(ALL_DICE_ROLLS.iter(), &mut game);
        let moves = Move::from_dices(&game, useable_dices.iter());
        for mv in moves {
            assert_eq!(game.get_state_len(), correct.get_state_len());
            game.make_move(&mv);
            correct.make_move(&move_to_correct(&mv, &dice_roll_to_correct(mv.dice_roll)));
            fields_equal(&game, &correct);
            assert_eq!(game.get_state_len(), correct.get_state_len());
            game.undo();
            correct.undo();
            assert_eq!(game.get_state_len(), correct.get_state_len());
        }
    }
}

#[test]
fn useable_dices() {
    for board_color in COLORS.iter().filter(|color| color.is_valid_board_color()) {
        let game = Game::new(board_color);
        let correct = correct::Game::new(&color_to_correct(&board_color));
        let useable_dices = get_useable_dices(ALL_DICE_ROLLS.iter(), &game);
        let correct_useable_dices =
            correct::get_useable_dices(correct::ALL_DICE_ROLLS.iter(), &correct);
        assert_eq!(
            useable_dices
                .iter()
                .map(|dice| dice_roll_to_correct(dice))
                .collect::<Vec<correct::DiceRoll>>()
                .iter()
                .collect::<HashSet<&correct::DiceRoll>>(),
            correct_useable_dices
                .into_iter()
                .collect::<HashSet<&correct::DiceRoll>>()
        );
    }
}

#[test]
fn moves_from_all_dices() {
    for board_color in COLORS.iter().filter(|color| color.is_valid_board_color()) {
        let mut game = Game::new(board_color);
        let mut correct = correct::Game::new(&color_to_correct(&board_color));
        for _ in 0..30 {
            let useable_dices = get_useable_dices(ALL_DICE_ROLLS.iter(), &mut game);
            let moves = Move::from_dices(&game, useable_dices.iter());
            let correct_useable_dices =
                correct::get_useable_dices(correct::ALL_DICE_ROLLS.iter(), &correct);
            let correct_moves = correct::Move::from_dices(&correct, correct_useable_dices.iter());
            for dice in &useable_dices {
                assert!(correct_useable_dices.contains(&&dice_roll_to_correct(dice)))
            }
            assert_eq!(useable_dices.len(), correct_useable_dices.len());
            for mv in &moves {
                assert!(
                    correct_moves
                        .contains(&move_to_correct(mv, &dice_roll_to_correct(mv.dice_roll)))
                );
            }
            assert_eq!(moves.len(), correct_moves.len());
            assert!(moves.len() > 0);
            game.make_move(&moves[0]);
            correct.make_move(&move_to_correct(
                &moves[0],
                &dice_roll_to_correct(moves[0].dice_roll),
            ));
        }
    }
}

#[test]
fn moves_from_certain_dices() {
    let ceratin_dices = ALL_DICE_ROLLS
        .into_iter()
        .filter(|dice_roll| {
            (dice_roll.color == Color::Blue && dice_roll.number == Some(2))
                || (dice_roll.color == Color::Red && dice_roll.number == Some(1))
                || dice_roll.color == Color::Rainbow
        })
        .collect::<Vec<DiceRoll>>();
    let correct_ceratin_dices = correct::ALL_DICE_ROLLS
        .into_iter()
        .filter(|dice_roll| {
            (dice_roll.color == correct::Color::Blue && dice_roll.number == Some(2))
                || (dice_roll.color == correct::Color::Red && dice_roll.number == Some(1))
                || dice_roll.color == correct::Color::Rainbow
        })
        .collect::<Vec<correct::DiceRoll>>();
    for board_color in COLORS.iter().filter(|color| color.is_valid_board_color()) {
        let mut game = Game::new(board_color);
        let mut correct = correct::Game::new(&color_to_correct(&board_color));
        for _ in 0..4 {
            let useable_dices = get_useable_dices(ceratin_dices.iter(), &mut game);
            let moves = Move::from_dices(&game, useable_dices.iter());
            let correct_useable_dices =
                correct::get_useable_dices(correct_ceratin_dices.iter(), &correct);
            let correct_moves = correct::Move::from_dices(&correct, correct_useable_dices.iter());
            for dice in &useable_dices {
                assert!(correct_useable_dices.contains(&&dice_roll_to_correct(dice)))
            }
            assert_eq!(useable_dices.len(), correct_useable_dices.len());
            for mv in &moves {
                assert!(
                    correct_moves
                        .contains(&move_to_correct(mv, &dice_roll_to_correct(mv.dice_roll)))
                );
            }
            assert_eq!(moves.len(), correct_moves.len());
            assert!(moves.len() > 0);
            game.make_move(&moves[0]);
            correct.make_move(&move_to_correct(
                &moves[0],
                &dice_roll_to_correct(moves[0].dice_roll),
            ));
        }
    }
}

#[test]
fn moves_from_two_rainbow_dices() {
    for board_color in COLORS.iter().filter(|color| color.is_valid_board_color()) {
        let mut game = Game::new(board_color);
        let mut correct = correct::Game::new(&color_to_correct(&board_color));
        let dices_with_rainbows_only = ALL_DICE_ROLLS
            .into_iter()
            .filter(|dice_roll| dice_roll.rainbows_needed() == 2)
            .collect::<Vec<DiceRoll>>();
        let correct_dices_with_rainbows_only = correct::ALL_DICE_ROLLS
            .into_iter()
            .filter(|dice_roll| dice_roll.rainbows_needed() == 2)
            .collect::<Vec<correct::DiceRoll>>();
        for _ in 0..4 {
            let useable_dices = get_useable_dices(dices_with_rainbows_only.iter(), &mut game);
            let moves = Move::from_dices(&game, useable_dices.iter());
            let correct_useable_dices =
                correct::get_useable_dices(correct_dices_with_rainbows_only.iter(), &correct);
            let correct_moves = correct::Move::from_dices(&correct, correct_useable_dices.iter());
            for dice in &useable_dices {
                assert!(correct_useable_dices.contains(&&dice_roll_to_correct(dice)))
            }
            assert_eq!(useable_dices.len(), correct_useable_dices.len());
            for mv in &moves {
                assert!(
                    correct_moves
                        .contains(&move_to_correct(mv, &dice_roll_to_correct(mv.dice_roll)))
                );
            }
            assert_eq!(moves.len(), correct_moves.len());
            assert!(moves.len() > 0);
            game.make_move(&moves[0]);
            correct.make_move(&move_to_correct(
                &moves[0],
                &dice_roll_to_correct(moves[0].dice_roll),
            ));
        }
    }
}

#[test]
fn moves_from_at_least_one_rainbow_dice() {
    for board_color in COLORS.iter().filter(|color| color.is_valid_board_color()) {
        let mut game = Game::new(board_color);
        let mut correct = correct::Game::new(&color_to_correct(&board_color));
        let dices_with_rainbows = ALL_DICE_ROLLS
            .into_iter()
            .filter(|dice_roll| dice_roll.rainbows_needed() != 0)
            .collect::<Vec<DiceRoll>>();
        let correct_dices_with_rainbows = correct::ALL_DICE_ROLLS
            .into_iter()
            .filter(|dice_roll| dice_roll.rainbows_needed() != 0)
            .collect::<Vec<correct::DiceRoll>>();
        for _ in 0..4 {
            let useable_dices = get_useable_dices(dices_with_rainbows.iter(), &mut game);
            let moves = Move::from_dices(&game, useable_dices.iter());
            let correct_useable_dices =
                correct::get_useable_dices(correct_dices_with_rainbows.iter(), &correct);
            let correct_moves = correct::Move::from_dices(&correct, correct_useable_dices.iter());
            for dice in &useable_dices {
                assert!(correct_useable_dices.contains(&&dice_roll_to_correct(dice)))
            }
            assert_eq!(useable_dices.len(), correct_useable_dices.len());
            for mv in &moves {
                assert!(
                    correct_moves
                        .contains(&move_to_correct(mv, &dice_roll_to_correct(mv.dice_roll)))
                );
            }
            assert_eq!(moves.len(), correct_moves.len());
            assert!(moves.len() > 0);
            game.make_move(&moves[0]);
            correct.make_move(&move_to_correct(
                &moves[0],
                &dice_roll_to_correct(moves[0].dice_roll),
            ));
        }
    }
}

#[test]
fn point_calculations() {
    for board_color in COLORS.iter().filter(|color| color.is_valid_board_color()) {
        let mut game = Game::new(board_color);
        let mut correct = correct::Game::new(&color_to_correct(&board_color));
        let useable_dices = get_useable_dices(ALL_DICE_ROLLS.iter(), &mut game);
        let moves = Move::from_dices(&game, useable_dices.iter());
        for mv in moves {
            game.make_move(&mv);
            correct.make_move(&move_to_correct(&mv, &dice_roll_to_correct(mv.dice_roll)));
            points_eq(&game, &correct);
            game.undo();
            correct.undo();
        }
    }
}

#[test]
fn best_move_start() {
    let mut threads = Vec::new();
    for board_color in COLORS.iter().filter(|color| color.is_valid_board_color()) {
        threads.push(std::thread::spawn(move || {
            best_move_start_board_color(board_color)
        }));
    }
    for thread in threads {
        thread.join().unwrap();
    }
}

#[ignore]
#[test]
fn best_move_start_non_determinism_0() {
    let mut threads = Vec::new();
    for board_color in COLORS.iter().filter(|color| color.is_valid_board_color()) {
        threads.push(std::thread::spawn(move || {
            best_move_start_board_color(board_color)
        }));
    }
    for thread in threads {
        thread.join().unwrap();
    }
}

#[ignore]
#[test]
fn best_move_start_non_determinism_1() {
    let mut threads = Vec::new();
    for board_color in COLORS.iter().filter(|color| color.is_valid_board_color()) {
        threads.push(std::thread::spawn(move || {
            best_move_start_board_color(board_color)
        }));
    }
    for thread in threads {
        thread.join().unwrap();
    }
}

#[ignore]
#[test]
fn best_move_start_non_determinism_2() {
    let mut threads = Vec::new();
    for board_color in COLORS.iter().filter(|color| color.is_valid_board_color()) {
        threads.push(std::thread::spawn(move || {
            best_move_start_board_color(board_color)
        }));
    }
    for thread in threads {
        thread.join().unwrap();
    }
}

fn best_move_start_board_color(board_color: &Color) {
    let mut game = Game::new(board_color);
    let mut correct = correct::Game::new(&color_to_correct(&board_color));

    let (tx, rx) = std::sync::mpsc::channel();
    let thread = std::thread::spawn(move || {
        let useable_dices = get_useable_dices(ALL_DICE_ROLLS.iter(), &mut game);
        let moves = Move::from_dices(&game, useable_dices.iter());
        tx.send(Move::best_move(&mut game, moves, DEPTH)).unwrap();
    });

    let correct_useable_dices =
        correct::get_useable_dices(correct::ALL_DICE_ROLLS.iter(), &mut correct);
    let correct_moves = correct::Move::from_dices(&correct, correct_useable_dices.iter());
    let correct_best_move_opt = correct::Move::best_move(&mut correct, correct_moves, DEPTH);

    let best_move_opt = rx.recv().unwrap();
    thread.join().unwrap();

    if let Some(best_move) = best_move_opt {
        assert!(correct_best_move_opt.is_some());
        let correct_best_move = correct_best_move_opt.unwrap();
        assert_eq!(
            best_move
                .positions
                .iter()
                .map(|position| position_to_correct(position))
                .collect::<HashSet<correct::Position>>(),
            correct_best_move.positions
        );
        assert_eq!(
            dice_roll_to_correct(&best_move.dice_roll).color,
            correct_best_move.dice_roll.color
        );
        assert_eq!(
            dice_roll_to_correct(&best_move.dice_roll).number,
            correct_best_move.dice_roll.number
        );
    } else {
        assert!(correct_best_move_opt.is_none());
    }
}

fn points_eq(game: &Game, correct: &correct::Game) {
    assert_eq!(game.all_points(), correct.all_points());
    for color in &COLORS {
        assert!(game.get_color_points(color) == correct.get_color_points(&color_to_correct(color)));
    }
    assert!(game.get_color_points_sum() == correct.get_color_points_sum());
    assert!(game.get_star_points() == correct.get_star_points());
    assert!(game.get_column_points() == correct.get_column_points());
}

fn fields_equal(game: &Game, correct: &correct::Game) {
    for x in 0..15 {
        for y in 0..7 {
            let game_field = game.get_field(x, y);
            let correct_field = correct.get_field(x, y);
            assert_eq!(game_field.star, correct_field.star);
            assert_eq!(game_field.reachable, correct_field.reachable);
            assert_eq!(color_to_correct(&game_field.color), correct_field.color);
        }
    }
}

fn color_to_correct(color: &Color) -> correct::Color {
    match color {
        Color::Blue => correct::Color::Blue,
        Color::Green => correct::Color::Green,
        Color::Orange => correct::Color::Orange,
        Color::Red => correct::Color::Red,
        Color::Yellow => correct::Color::Yellow,
        Color::Rainbow => correct::Color::Rainbow,
    }
}

fn move_to_correct<'a>(mv: &Move<'a>, dice_roll: &'a correct::DiceRoll) -> correct::Move<'a> {
    correct::Move {
        positions: mv
            .positions
            .iter()
            .map(|position| position_to_correct(position))
            .collect(),
        dice_roll,
    }
}

fn dice_roll_to_correct(dice_roll: &DiceRoll) -> correct::DiceRoll {
    correct::DiceRoll {
        color: color_to_correct(&dice_roll.color),
        number: dice_roll.number,
    }
}

fn position_to_correct(position: &Position) -> correct::Position {
    correct::Position {
        x: position.x,
        y: position.y,
    }
}
