use crate::predefined_fields;
use std::collections::HashSet;

pub struct Game {
    state: State,
}

struct State {
    board: Board,
    closed_colors: HashSet<Color>,
    closed_columns: HashSet<usize>,
    rainbows: u8,
}

struct Board {
    fields: [[Field; 7]; 15],
}

#[derive(Clone, Copy)]
pub struct Field {
    pub color: Color,
    pub star: bool,
    pub marked: bool,
    pub reachable: bool,
}

pub struct Move<'a> {
    pub positions: &'a Vec<Position>,
    pub game: &'a Game,
}

impl<'a> Move<'a> {
    pub fn new(game: &'a Game, positions: &'a Vec<Position>) -> Self {
        Self { positions, game }
    }
}

impl Field {
    pub fn new(color: Color, star: bool) -> Self {
        Self {
            color,
            star,
            marked: false,
            reachable: false,
        }
    }
}

#[derive(Debug, Clone)]
pub struct DiceRoll {
    color: Color,
    number: Option<u8>,
}

impl DiceRoll {
    fn new(color: Color, number: Option<u8>) -> Self {
        Self { color, number }
    }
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

    pub fn is_valid(&self, game: &Game, reachable_positions: &Vec<Position>) -> bool {
        let color = self.color;
        if color == Color::Rainbow {
            if game.state.rainbows == 0 || game.state.rainbows < 2 && self.number.is_none() {
                return false;
            }
            let number = self.number;
            let dices: [Self; 5] = [
                Self::new(Color::Blue, number),
                Self::new(Color::Green, number),
                Self::new(Color::Orange, number),
                Self::new(Color::Red, number),
                Self::new(Color::Yellow, number),
            ];
            return dices.into_iter().fold(false, |acc, dice| {
                acc || dice.is_valid(game, reachable_positions)
            });
        }
        if let Some(number) = self.number {
            reachable_positions
                .iter()
                .filter(|position| game.get_field_u8(position.x, position.y).color == color)
                .fold(false, |acc, position| {
                    acc || game.state.board.can_be_filled_with(
                        *position,
                        color,
                        number,
                        &mut HashSet::new(),
                    )
                })
        } else {
            if game.state.rainbows == 0 || game.state.rainbows < 2 && self.color == Color::Rainbow {
                return false;
            }
            let dices: [Self; 5] = [
                Self::new(color, Some(1)),
                Self::new(color, Some(2)),
                Self::new(color, Some(3)),
                Self::new(color, Some(4)),
                Self::new(color, Some(5)),
            ];
            dices.into_iter().fold(false, |acc, dice| {
                acc || dice.is_valid(game, reachable_positions)
            })
        }
    }
}

#[derive(Debug, Hash, PartialEq, Eq, Clone, Copy)]
pub struct Position {
    x: u8,
    y: u8,
}

impl Position {
    pub fn new_usize(x: usize, y: usize) -> Self {
        Self {
            x: x as u8,
            y: y as u8,
        }
    }
    fn new(x: u8, y: u8) -> Self {
        Self {
            x: x as u8,
            y: y as u8,
        }
    }
    pub fn get_reachable_positions(game: &Game) -> Vec<Self> {
        let fields = &game.state.board.fields;
        let mut positions = Vec::new();
        for x in 0..15 {
            for y in 0..7 {
                if fields[x][y].reachable {
                    positions.push(Self::new_usize(x, y));
                }
            }
        }
        positions
    }
    fn get_neighbours(&self) -> [Self; 4] {
        let x = self.x;
        let y = self.y;
        [
            Self::new(x, y.wrapping_sub(1)),
            Self::new(x, y + 1),
            Self::new(x.wrapping_sub(1), y),
            Self::new(x + 1, y),
        ]
    }
    fn out_of_bounds(&self) -> bool {
        self.x >= 15 || self.y >= 7
    }
}

#[derive(PartialEq, Debug, Clone, Copy)]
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
        self.state.board.colors_finished() >= 2 || self.state.closed_colors.len() >= 2
    }
    pub fn get_field(&self, x: usize, y: usize) -> &Field {
        &self.state.board.fields[x][y]
    }
    pub fn get_field_u8(&self, x: u8, y: u8) -> &Field {
        &self.state.board.fields[x as usize][y as usize]
    }
}

impl State {
    fn new(color: Color) -> Self {
        Self {
            board: Board::new(color),
            rainbows: 8,
            closed_colors: HashSet::new(),
            closed_columns: HashSet::new(),
        }
    }
}

impl Board {
    fn new(color: Color) -> Self {
        let mut board = match color {
            Color::Rainbow => Self {
                fields: predefined_fields::rainbow_field(),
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

    fn can_be_filled_with(
        &self,
        position: Position,
        color: Color,
        number: u8,
        visited: &mut HashSet<Position>,
    ) -> bool {
        let field = &self.fields[position.x as usize][position.y as usize];
        if !(field.color == color) || field.marked {
            return false;
        }
        if number <= 1 {
            return true;
        }
        visited.insert(position);
        visited
            .iter()
            .fold(HashSet::new(), |mut acc: HashSet<Position>, position| {
                acc.extend(
                    position.get_neighbours().iter().filter(|position| {
                        !(position.out_of_bounds() || visited.contains(position))
                    }),
                );
                acc
            })
            .into_iter()
            .fold(false, |acc, position| {
                acc || self.can_be_filled_with(position, color, number - 1, visited)
            })
    }
}
