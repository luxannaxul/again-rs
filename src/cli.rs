use crate::game::{Color, DiceRoll, Field, Game, Move, Position};
use colored::Colorize;
use console::Term;

pub struct RGB((u8, u8, u8));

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
    Exit,
    NextMove,
    CloseColumns,
    CloseColors,
}

pub fn menu(term: &Term) -> Action {
    loop {
        println_rgb("0 => Exit", &RGB::light_lilac());
        println_rgb("1 => Next Move", &&RGB::light_green());
        println_rgb("2 => Close Columns", &&RGB::light_blue());
        println_rgb("3 => Close Colors", &&RGB::light_blue());
        let input = Term::read_line(&term).unwrap();
        term.clear_last_lines(5).unwrap();
        if input == "0".to_string() {
            return Action::Exit;
        }
        if input == "1".to_string() {
            return Action::NextMove;
        }
        if input == "2".to_string() {
            return Action::CloseColumns;
        }
        if input == "3".to_string() {
            return Action::CloseColors;
        }
    }
}

pub fn get_usable_dices(all_dices: Vec<DiceRoll>, game: &Game) -> Vec<DiceRoll> {
    let reachable_positions = &Position::get_reachable_positions(game);
    let usable_dices = all_dices.into_iter().fold(Vec::new(), |mut acc, dice| {
        if dice.is_valid(game, reachable_positions) {
            acc.push(dice);
        }
        acc
    });
    if usable_dices.len() == 0 {
        println_rgb("You can't make any move", &RGB::light_lilac());
    }
    usable_dices
}

pub fn get_dices(term: &Term) -> Vec<DiceRoll> {
    let colors = get_colors(term);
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
}

pub fn is_correct(term: &Term) -> bool {
    println_rgb("confirm with c..", &RGB::cyan());
    let input = Term::read_line(&term).unwrap();
    term.clear_last_lines(2).unwrap();
    input == "c"
}

fn get_numbers(term: &Term) -> [bool; 6] {
    println_rgb("1..=5, ?..", &RGB::cyan());
    let input = Term::read_line(&term).unwrap();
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

fn get_colors(term: &Term) -> [bool; 6] {
    print_rgb("g = green, ", &RGB::green());
    print_rgb("y = yellow, ", &RGB::yellow());
    print_rgb("b = blue, ", &RGB::blue());
    print_rgb("r = red, ", &RGB::red());
    print_rgb("o = orange, ", &RGB::orange());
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
    let input = Term::read_line(&term).unwrap();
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
    if colors.contains(&true) {
        println!();
    }
}

pub fn print_game(game: &Game) {
    clearscreen::clear().unwrap();
    print_header();
    for y in 0..7 {
        for x in 0..15 {
            print_field(game.get_field(x, y), false);
        }
        println!();
    }
    println!();
}

pub fn show_move(mv: &Move, term: &Term) {
    clearscreen::clear().unwrap();
    print_header();
    for y in 0..7 {
        for x in 0..15 {
            if mv.positions.contains(&Position::new_usize(x, y)) {
                print_field(mv.game.get_field(x, y), true);
            } else {
                print_field(mv.game.get_field(x, y), false);
            }
        }
        println!();
    }
    println!();
    Term::read_line(&term).unwrap();
}

fn print_header() {
    println_rgb("abcdefghijklmno", &RGB::cyan());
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

fn print_field(field: &Field, highlight: bool) {
    let color = field_color_to_colored_color(field);
    let mut colored_string;
    if field.star {
        colored_string = "☆".color(color);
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
        print!(
            "{}",
            colored_string.on_color(colored::Color::TrueColor { r: 0, g: 0, b: 0 })
        );
    } else {
        print!("{}", colored_string);
    }
}

fn field_color_to_colored_color(field: &Field) -> colored::Color {
    let color = match field.color {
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
        _ => panic!("no valid color"),
    };
    color
}
