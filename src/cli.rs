use std::{collections::HashSet, time::Instant};

use crate::game::{COLORS, Color, DiceRoll, Field, Game, Move, Position, get_useable_dices};
use colored::Colorize;
use console::Term;
use rand::{RngCore, rngs::ThreadRng};

struct RGB((u8, u8, u8));

impl RGB {
    fn red() -> Self {
        Self((u8::MAX, 0, 0))
    }
    fn green() -> Self {
        Self((0, u8::MAX, 0))
    }
    fn blue() -> Self {
        Self((0, 0, u8::MAX))
    }
    fn cyan() -> Self {
        Self((0, u8::MAX, u8::MAX))
    }
    fn orange() -> Self {
        Self((u8::MAX, u8::MAX / 2, 0))
    }
    fn yellow() -> Self {
        Self((u8::MAX, u8::MAX, 0))
    }
    fn pink() -> Self {
        Self((u8::MAX, 0, u8::MAX / 2))
    }
    fn light_blue() -> Self {
        Self((0, u8::MAX / 2, u8::MAX))
    }
    fn light_green() -> Self {
        Self((0, u8::MAX, u8::MAX / 2))
    }
    fn lilac() -> Self {
        Self((u8::MAX / 2, 0, u8::MAX))
    }
    fn light_lilac() -> Self {
        Self((u8::MAX, 0, u8::MAX))
    }
}

pub enum Action {
    NextMove,
    CloseColumns,
    CloseColors,
    Undo,
}

pub fn menu(term: &Term) -> Option<Action> {
    println_rgb("1 => Next Move", &&RGB::cyan());
    println_rgb("2 => Close Columns", &&RGB::cyan());
    println_rgb("3 => Close Colors", &&RGB::cyan());
    println_rgb("4 => Undo", &&RGB::cyan());
    let input = term.read_char().unwrap();
    term.clear_last_lines(4).unwrap();
    if input == '1' {
        return Some(Action::NextMove);
    }
    if input == '2' {
        return Some(Action::CloseColumns);
    }
    if input == '3' {
        return Some(Action::CloseColors);
    }
    if input == '4' {
        return Some(Action::Undo);
    }
    None
}

// pub fn get_usable_dices<'a>(all_dices: &'a Vec<DiceRoll>, game: &mut Game) -> Vec<&'a DiceRoll> {
//     let reachable_positions = &Position::get_reachable_positions(game);
//     let usable_dices = all_dices.iter().fold(Vec::new(), |mut acc, dice| {
//         if dice.is_valid(game, reachable_positions) {
//             acc.push(dice);
//         }
//         acc
//     });
//     usable_dices
// }

pub fn get_dices<'a>(term: &Term) -> Vec<DiceRoll> {
    let colors = get_colors(term);
    if colors.contains(&true) {
        print_colors(colors);
        let numbers = get_numbers(term);
        print_numbers(numbers);
        colors
            .into_iter()
            .enumerate()
            .fold(Vec::new(), |acc, (color_as_index, exists)| {
                if exists {
                    numbers
                        .iter()
                        .enumerate()
                        .fold(acc, |mut acc, (number_as_index, exists)| {
                            if *exists {
                                acc.push(DiceRoll::from_indices(color_as_index, number_as_index));
                            }
                            acc
                        })
                } else {
                    acc
                }
            })
    } else {
        Vec::new()
    }
}

fn get_numbers(term: &Term) -> [bool; 6] {
    println_rgb("1..=5, ?..", &RGB::cyan());
    let input = term.read_line().unwrap();
    term.clear_last_lines(2).unwrap();
    [
        input.contains("1"),
        input.contains("2"),
        input.contains("3"),
        input.contains("4"),
        input.contains("5"),
        input.contains("?"),
    ]
}

pub fn get_colors(term: &Term) -> [bool; 6] {
    print_rgb("g ", &RGB::green());
    print_rgb("y ", &RGB::yellow());
    print_rgb("b ", &RGB::blue());
    print_rgb("r ", &RGB::red());
    print_rgb("o ", &RGB::orange());
    print_rgb("x ", &RGB::pink());
    print_rgb("= ", &&RGB::light_lilac());
    print_rgb("r", &RGB::lilac());
    print_rgb("a", &RGB::blue());
    print_rgb("i", &&RGB::light_blue());
    print_rgb("n", &RGB::cyan());
    print_rgb("b", &RGB::light_green());
    print_rgb("o", &RGB::green());
    print_rgb("w", &RGB::yellow());
    print_rgb(".", &RGB::orange());
    println_rgb(".", &RGB::red());
    let input = term.read_line().unwrap();
    term.clear_last_lines(2).unwrap();
    [
        input.contains("g"),
        input.contains("y"),
        input.contains("b"),
        input.contains("r"),
        input.contains("o"),
        input.contains("x"),
    ]
}

pub fn close_columns(game: &mut Game, term: &Term) {
    println_rgb("columns to close..", &RGB::cyan());
    let input = term.read_line().unwrap();
    term.clear_last_lines(2).unwrap();
    let mut valid = false;
    for i in 0..15 {
        if input.contains((i + 'a' as u8) as char) {
            valid = true;
            print_rgb(&format!("{} ", (i + 'a' as u8) as char), &RGB::cyan());
        }
    }
    if !valid {
        return;
    }
    game.make_move(&Move::new(HashSet::new(), &DiceRoll::dummy()));
    for i in 0..15 {
        if input.contains((i + 'a' as u8) as char) {
            game.get_mut_state().closed_columns.insert(i);
        }
    }
}

pub fn close_colors(game: &mut Game, term: &Term) {
    let colors = get_colors(&term);
    if colors.contains(&true) {
        print_colors(colors);
        game.make_move(&Move::new(HashSet::new(), &DiceRoll::dummy()));
        for i in 0..5 {
            if colors[i] {
                game.get_mut_state().closed_colors.insert(COLORS[i]);
            }
        }
    }
}

fn print_numbers(numbers: [bool; 6]) {
    let color = &RGB::cyan();
    if numbers[0] {
        print_rgb("1 ", color);
    }
    if numbers[1] {
        print_rgb("2 ", color);
    }
    if numbers[2] {
        print_rgb("3 ", color);
    }
    if numbers[3] {
        print_rgb("4 ", color);
    }
    if numbers[4] {
        print_rgb("5 ", color);
    }
    if numbers[5] {
        print_rgb("?", color);
    }
    if numbers.contains(&true) {
        println!();
    }
}

fn print_colors(colors: [bool; 6]) {
    if colors[0] {
        print_rgb("green ", &RGB::green());
    }
    if colors[1] {
        print_rgb("yellow ", &RGB::yellow());
    }
    if colors[2] {
        print_rgb("blue ", &RGB::blue());
    }
    if colors[3] {
        print_rgb("red ", &RGB::red());
    }
    if colors[4] {
        print_rgb("orange ", &RGB::orange());
    }
    if colors[5] {
        print_rgb("r", &RGB::red());
        print_rgb("a", &&RGB::orange());
        print_rgb("i", &&RGB::yellow());
        print_rgb("n", &&RGB::green());
        print_rgb("b", &RGB::cyan());
        print_rgb("o", &RGB::blue());
        print_rgb("w", &RGB::light_lilac());
    }
    println!();
}

pub fn print_game(game: &Game) {
    print_game_mv(game, &Move::new(HashSet::new(), &DiceRoll::dummy()));
}

pub fn show_move(game: &mut Game, mv: &Move) {
    print_game_mv(game, mv);
}

fn print_game_mv(game: &Game, mv: &Move) {
    clearscreen::clear().unwrap();
    print_header(&game);
    for y in 0..7 {
        for x in 0..15 {
            if mv.positions.contains(&Position::new_usize(x, y)) {
                print_field(game, x, y, true);
            } else {
                print_field(game, x, y, false);
            }
        }
        match y {
            0 => print_color_points(game, &Color::Yellow),
            1 => print_color_points(game, &Color::Blue),
            2 => print_color_points(game, &Color::Red),
            3 => print_color_points(game, &Color::Orange),
            4 => {
                print_bonus(game);
            }
            5 => print_rainbows(game),
            6 => {
                print_rgb(" ✩ ", &RGB::cyan());
                println_rgb(&game.get_star_points().to_string(), &RGB::cyan());
            }
            _ => unreachable!(),
        }
    }
    for point in game.get_column_points() {
        print_rgb(&point.to_string(), &RGB::cyan());
    }
    print!(" ");
    if game.is_over() {
        println!("{}", game.all_points().to_string().blink());
    } else {
        println!("{}", game.all_points());
    }
    println!();
    if mv.positions.len() != 0 {
        print_colors(dice_rool_print_color(mv.dice_roll));
        print_numbers(dice_roll_print_number(mv.dice_roll));
    }
}

fn print_bonus(game: &Game) {
    print_rgb(" b", &RGB::green());
    print_rgb("o", &RGB::yellow());
    print_rgb("n", &RGB::blue());
    print_rgb("u", &RGB::red());
    print_rgb("s ", &RGB::orange());
    print_color_points_sum(game);
}

fn dice_roll_print_number(dice_roll: &DiceRoll) -> [bool; 6] {
    if let Some(number) = dice_roll.number {
        [
            number == 1,
            number == 2,
            number == 3,
            number == 4,
            number == 5,
            false,
        ]
    } else {
        [false, false, false, false, false, true]
    }
}

fn dice_rool_print_color(dice_roll: &DiceRoll) -> [bool; 6] {
    let color = dice_roll.color;
    [
        color == Color::Green,
        color == Color::Yellow,
        color == Color::Blue,
        color == Color::Red,
        color == Color::Orange,
        color == Color::Rainbow,
    ]
}

fn print_rainbows(game: &Game) {
    print_rgb(" r", &RGB::red());
    print_rgb("a", &RGB::pink());
    print_rgb("i", &RGB::light_lilac());
    print_rgb("n", &RGB::lilac());
    print_rgb("b", &RGB::blue());
    print_rgb("o", &RGB::light_blue());
    print_rgb("w", &RGB::cyan());
    print_rgb("s ", &RGB::light_green());
    let rainbow_colors: [&RGB; 9] = [
        &RGB::red(),
        &RGB::pink(),
        &RGB::light_lilac(),
        &RGB::lilac(),
        &RGB::blue(),
        &RGB::light_blue(),
        &RGB::cyan(),
        &RGB::light_green(),
        &RGB::green(),
    ];
    let rainbows = game.get_state().rainbows;
    println_rgb(&rainbows.to_string(), rainbow_colors[rainbows as usize]);
}

fn print_header(game: &Game) {
    for i in 0..15 {
        let c = ('a' as u8 + i) as char;
        if game.get_state().board.column_finished(i) {
            if game.get_state().closed_columns.contains(&i) {
                print!(
                    "{}",
                    c.to_string()
                        .color(colored::Color::TrueColor {
                            r: 0,
                            g: u8::MAX,
                            b: u8::MAX
                        })
                        .underline()
                        .strikethrough()
                )
            } else {
                print!(
                    "{}",
                    c.to_string()
                        .color(colored::Color::TrueColor {
                            r: 0,
                            g: u8::MAX,
                            b: u8::MAX
                        })
                        .strikethrough()
                )
            }
        } else {
            if game.get_state().closed_columns.contains(&i) {
                print!(
                    "{}",
                    c.to_string()
                        .color(colored::Color::TrueColor {
                            r: 0,
                            g: u8::MAX,
                            b: u8::MAX
                        })
                        .underline()
                )
            } else {
                print!(
                    "{}",
                    c.to_string().color(colored::Color::TrueColor {
                        r: 0,
                        g: u8::MAX,
                        b: u8::MAX
                    })
                )
            }
        }
    }
    print_color_points(game, &Color::Green);
}

fn print_color_points(game: &Game, color: &Color) {
    print!(" ");
    if game.get_state().closed_colors.contains(color) {
        println!(
            "{}",
            &game
                .get_color_points(color)
                .to_string()
                .color(colored_color_from_color(&color))
                .underline()
        );
    } else {
        println!(
            "{}",
            &game
                .get_color_points(color)
                .to_string()
                .color(colored_color_from_color(&color))
        );
    }
}

fn print_color_points_sum(game: &Game) {
    println_rgb(&game.get_color_points_sum().to_string(), &RGB::cyan());
}

fn println_rgb(text: &str, RGB((r, g, b)): &RGB) {
    println!(
        "{}",
        text.to_string().color(colored::Color::TrueColor {
            r: *r,
            g: *g,
            b: *b
        })
    )
}

fn print_rgb(text: &str, RGB((r, g, b)): &RGB) {
    print!(
        "{}",
        text.to_string().color(colored::Color::TrueColor {
            r: *r,
            g: *g,
            b: *b
        })
    )
}

fn print_field(game: &Game, x: usize, y: usize, highlight: bool) {
    let field = game.get_field(x, y);
    let color = field_color_to_colored_color(field);
    let mut colored_string;
    if field.star {
        colored_string = "✩".color(color);
    } else {
        colored_string = "▢".color(color);
    }
    if field.marked {
        colored_string = colored_string.strikethrough();
    }
    if field.reachable {
        colored_string = colored_string.underline();
    }
    if highlight {
        print!("{}", colored_string.blink());
    } else {
        print!("{}", colored_string);
    }
}

fn colored_color_from_color(color: &Color) -> colored::Color {
    match color {
        Color::Blue => colored::Color::TrueColor {
            r: 0,
            g: 0,
            b: u8::MAX,
        },
        Color::Green => colored::Color::TrueColor {
            r: 0,
            g: u8::MAX,
            b: 0,
        },
        Color::Orange => colored::Color::TrueColor {
            r: u8::MAX,
            g: u8::MAX / 2,
            b: 0,
        },
        Color::Red => colored::Color::TrueColor {
            r: u8::MAX,
            g: 0,
            b: 0,
        },
        Color::Yellow => colored::Color::TrueColor {
            r: u8::MAX,
            g: u8::MAX,
            b: 0,
        },
        _ => unreachable!(),
    }
}

fn field_color_to_colored_color(field: &Field) -> colored::Color {
    colored_color_from_color(&field.color)
}

pub fn is_over(term: &Term) -> bool {
    println_rgb("game over", &RGB::cyan());
    is_correct(term)
}

fn is_correct(term: &Term) -> bool {
    println_rgb("confirm with c..", &RGB::cyan());
    let c = term.read_char().unwrap();
    c == 'c'
}

pub(crate) fn next_move(game: &mut Game, term: &Term, depth: u8) {
    let dices = get_dices(&term);
    if dices.is_empty() {
        return;
    }
    let usable_dices = get_useable_dices(dices.iter(), game);

    if usable_dices.len() == 0 {
        println_rgb("You can't make any move", &RGB::light_lilac());
        term.read_char().unwrap();
        return;
    }
    let moves = Move::from_dices(game, usable_dices.iter());
    let start_time = Instant::now();
    if let Some(best_move) = Move::nice_move(game, moves, depth) {
        show_move(game, &best_move);
        println!("{:?}", Instant::elapsed(&start_time));
        term.read_char().unwrap();
        game.make_move(&best_move);
    } else {
        println_rgb("You don't make any move", &RGB::light_lilac());
        println!("{:?}", Instant::elapsed(&start_time));
        term.read_char().unwrap();
        return;
    }
}

pub(crate) fn next_random_move(game: &mut Game, depth: u8, rng: &mut ThreadRng) {
    let color0 = rng.next_u32() as usize % 6;
    let color1 = rng.next_u32() as usize % 6;
    let number0 = rng.next_u32() as usize % 6;
    let number1 = rng.next_u32() as usize % 6;
    let dice1 = DiceRoll::from_indices(color0, number0);
    let dice2 = DiceRoll::from_indices(color0, number1);
    let dice3 = DiceRoll::from_indices(color1, number0);
    let dice4 = DiceRoll::from_indices(color1, number1);
    let dices = [dice1, dice2, dice3, dice4];
    let usable_dices = get_useable_dices(dices.iter(), game);

    if usable_dices.len() == 0 {
        return;
    }
    let moves = Move::from_dices(game, usable_dices.iter());
    if let Some(best_move) = Move::nice_move(game, moves, depth) {
        game.do_move(&best_move);
    }
}

pub(crate) fn get_board_color(term: &Term) -> Color {
    loop {
        clearscreen::clear().unwrap();
        println_rgb("choose board color", &RGB::cyan());
        let colors = get_colors(&term);
        if colors.iter().filter(|exists| **exists).count() == 1 {
            if color_from_bool_array(colors).is_valid_board_color() {
                return color_from_bool_array(colors);
            }
        }
    }
}

fn color_from_bool_array(colors: [bool; 6]) -> Color {
    if colors[0] {
        Color::Green
    } else if colors[1] {
        Color::Yellow
    } else if colors[2] {
        Color::Blue
    } else if colors[3] {
        Color::Red
    } else if colors[4] {
        Color::Orange
    } else {
        Color::Rainbow
    }
}
