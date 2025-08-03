use crate::predefined_fields;

pub struct Game {
    state: State,
}

struct State {
    board: Board,
    move_num: u8,
}

struct Board {
    fields: [[Field; 7]; 15],
}

pub struct Field {
    pub(crate) color: Color,
    pub(crate) star: bool,
    pub(crate) marked: bool,
    pub(crate) reachable: bool,
}

#[derive(Debug)]
pub struct DiceRoll {
    color: Color,
    number: Option<u8>,
}

impl DiceRoll {
    pub fn from_indices(color_as_index: usize, number_as_index: usize) -> Self {
        let color = match color_as_index {
            0 => Color::Green,
            1 => Color::Yellow,
            2 => Color::Blue,
            3 => Color::Red,
            4 => Color::Orange,
            5 => Color::Rainbow,
            _ => panic!("invalid index for color"),
        };
        let number = match number_as_index {
            5 => None,
            x => Some(x as u8 + 1),
        };
        if let Some(x) = number {
            if x > 5 {
                panic!("invalid index for color")
            }
        }
        Self { color, number }
    }
}

#[derive(PartialEq, Debug)]
pub enum Color {
    Blue,
    Green,
    Orange,
    Rainbow,
    Red,
    Yellow,
}

impl Game {
    pub fn new(board_color: Color) -> Self {
        Game {
            state: State::new(board_color),
        }
    }
    pub fn is_over(&self) -> bool {
        self.state.board.colors_finished() >= 2
    }
    pub fn get_field(&self, x: usize, y: usize) -> &Field {
        &self.state.board.fields[x][y]
    }
}

impl State {
    fn new(color: Color) -> Self {
        Self {
            board: Board::new(color),
            move_num: 0,
        }
    }
}

impl Board {
    fn new(color: Color) -> Self {
        let mut board = match color {
            Color::Rainbow => Self {
                fields: predefined_fields::RAINBOW_FIELD,
            },
            _ => panic!("invalid Board Color"),
        };
        // set H as reachable
        for y in 0..7 {
            board.fields[7][y].reachable = true;
        }
        board
    }
    fn colors_finished(&self) -> u8 {
        let mut colors_finished = 0;
        let colors = [
            Color::Blue,
            Color::Green,
            Color::Orange,
            Color::Red,
            Color::Yellow,
        ];
        for color in colors {
            if self.color_finished(color) {
                colors_finished += 1;
            }
        }
        colors_finished
    }
    fn color_finished(&self, color: Color) -> bool {
        for x in 0..15 {
            for y in 0..7 {
                let field = &self.fields[x][y];
                if field.color == color && !field.marked {
                    return false;
                }
            }
        }
        true
    }
}
