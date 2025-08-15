use std::{
    collections::{HashMap, HashSet},
    fmt::Display,
};

const MAX_COMPONENT_SIZE: u8 = 6;

#[allow(unused)]
pub mod correct;

#[cfg(test)]
mod tests;

pub const COLORS: [Color; 5] = [
    Color::Green,
    Color::Yellow,
    Color::Blue,
    Color::Red,
    Color::Orange,
];

pub struct Game {
    states: Vec<State>,
    blocks: HashMap<Position, Block>,
}

#[derive(Clone)]
pub struct State {
    pub board: Board,
    pub closed_colors: HashSet<Color>,
    pub closed_columns: HashSet<u8>,
    pub rainbows: u8,
}

#[derive(Clone)]
pub struct Board {
    fields: [[Field; 7]; 15],
}

#[derive(Clone, Copy)]
pub struct Field {
    pub color: Color,
    pub star: bool,
    pub marked: bool,
    pub reachable: bool,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Move<'a> {
    pub positions: HashSet<Position>,
    pub dice_roll: &'a DiceRoll,
}

#[derive(PartialEq, Eq, Hash)]
struct Block {
    color: Color,
    size: u8,
}

impl Block {
    fn from_position(game: &Game, position: &Position) -> Self {
        Self {
            color: game.field_from_position(position).color,
            size: Self::size_calculator(game, position, MAX_COMPONENT_SIZE),
        }
    }
    fn size_calculator(game: &Game, position: &Position, size: u8) -> u8 {
        for color in COLORS {
            if game.get_state().board.can_be_filled_with(
                position.clone(),
                color,
                size,
                &mut HashSet::new(),
            ) {
                return size;
            }
        }
        Self::size_calculator(game, position, size - 1)
    }
}

impl<'a> Move<'a> {
    pub fn new(positions: HashSet<Position>, dice_roll: &'a DiceRoll) -> Self {
        Self {
            positions,
            dice_roll,
        }
    }

    pub fn from_dices(
        game: &Game,
        useable_dices_iter: std::slice::Iter<'_, &'a DiceRoll>,
    ) -> Vec<Self> {
        let reachable_positions = &Position::get_reachable_positions(game);
        let mut all_moves = Vec::with_capacity(1);
        let mut visited = HashSet::with_capacity(1);
        for useable_dice in useable_dices_iter {
            Self::calling_from_dice(
                game,
                useable_dice,
                reachable_positions,
                &mut all_moves,
                &mut visited,
            );
        }
        // hash map for filtering only the biggest moves containing stars for one block
        let mut hash_map: HashMap<&Block, HashMap<u8, Vec<Move>>> = HashMap::new();
        all_moves.into_iter().for_each(|mv| {
            let rainbows = mv.dice_roll.rainbows_needed();
            let block = game
                .blocks
                .get(&mv.positions.iter().next().unwrap())
                .unwrap();
            if let Some(moves_array) = hash_map.get_mut(block) {
                if let Some(moves) = moves_array.get_mut(&rainbows) {
                    let existing_len = moves[0].positions.len();
                    let existing_star =
                        moves[0]
                            .positions
                            .iter()
                            .fold(false, |star_was_there, position| {
                                star_was_there || game.field_from_position(position).star
                            });
                    let mv_len = &mv.positions.len();
                    let mv_star = mv.positions.iter().fold(false, |star_was_there, position| {
                        star_was_there || game.field_from_position(position).star
                    });
                    if existing_len < *mv_len {
                        // insert mv as only mv
                        moves.clear();
                        moves.push(mv);
                    } else if existing_len == *mv_len {
                        if !existing_star && mv_star {
                            // insert mv as only mv
                            moves.clear();
                            moves.push(mv);
                        } else if (existing_star == mv_star)
                            && moves
                                .iter()
                                .all(|existing_mv| existing_mv.positions.ne(&mv.positions))
                        {
                            moves.push(mv);
                        }
                    }
                } else {
                    moves_array.insert(rainbows, vec![mv]);
                }
            } else {
                // insert mv as only mv
                hash_map.insert(block, HashMap::new());
                hash_map.get_mut(block).unwrap().insert(rainbows, vec![mv]);
            }
        });
        let mut zero_rainbows: Vec<Move> = hash_map
            .values_mut()
            .filter(|x| x.get(&0).is_some())
            .map(|x| x.remove(&0).unwrap())
            .flatten()
            .collect();
        let mut one_rainbow: Vec<Move> = hash_map
            .values_mut()
            .filter(|x| x.get(&1).is_some())
            .map(|x| x.remove(&1).unwrap())
            .flatten()
            .collect();
        // one rainbow filtering for moves which are not contained in zero rainbows
        one_rainbow = one_rainbow
            .into_iter()
            .filter(|mv| {
                zero_rainbows
                    .iter()
                    .map(|mv2| &mv2.positions)
                    .all(|positions| positions.ne(&mv.positions))
            })
            .collect();
        // two rainbows filtering for moves which are not contained in lower rainbows
        let mut two_rainbows: Vec<Move> = hash_map
            .values_mut()
            .filter(|x| x.get(&2).is_some())
            .map(|x| x.remove(&2).unwrap())
            .flatten()
            .collect();
        two_rainbows = two_rainbows
            .into_iter()
            .filter(|mv| {
                zero_rainbows
                    .iter()
                    .map(|mv2| &mv2.positions)
                    .all(|positions| positions.ne(&mv.positions))
                    && one_rainbow
                        .iter()
                        .map(|mv2| &mv2.positions)
                        .all(|positions| positions.ne(&mv.positions))
            })
            .collect();
        // combining all different rainbow costs into zero rainbows
        zero_rainbows.extend({
            one_rainbow.extend(two_rainbows);
            one_rainbow
        });
        zero_rainbows
    }

    fn from_one_dice(game: &Game, useable_dice: &'a DiceRoll) -> Vec<Self> {
        let reachable_positions = &Position::get_reachable_positions(game);
        let mut all_moves = Vec::with_capacity(1);
        let mut visited = HashSet::with_capacity(1);
        Self::calling_from_dice(
            game,
            useable_dice,
            reachable_positions,
            &mut all_moves,
            &mut visited,
        );
        // hash map for filtering only the biggest moves containing stars for one block
        let mut hash_map: HashMap<&Block, Vec<Move>> = HashMap::new();
        all_moves.into_iter().for_each(|mv| {
            let block = game
                .blocks
                .get(&mv.positions.iter().next().unwrap())
                .unwrap();
            if let Some(moves) = hash_map.get_mut(block) {
                let existing_len = moves[0].positions.len();
                let existing_star =
                    moves[0]
                        .positions
                        .iter()
                        .fold(false, |star_was_there, position| {
                            star_was_there || game.field_from_position(position).star
                        });
                let mv_len = &mv.positions.len();
                let mv_star = mv.positions.iter().fold(false, |star_was_there, position| {
                    star_was_there || game.field_from_position(position).star
                });
                if existing_len < *mv_len {
                    // insert mv as only mv
                    moves.clear();
                    moves.push(mv);
                } else if existing_len == *mv_len {
                    if !existing_star && mv_star {
                        // insert mv as only mv
                        moves.clear();
                        moves.push(mv);
                    } else if (existing_star == mv_star)
                        && moves
                            .iter()
                            .all(|existing_mv| existing_mv.positions.ne(&mv.positions))
                    {
                        moves.push(mv);
                    }
                }
            } else {
                // insert mv as only mv
                hash_map.insert(block, vec![mv]);
            }
        });
        hash_map.into_values().flatten().collect()
    }

    fn calling_from_dice<'b>(
        game: &Game,
        useable_dice: &'a DiceRoll,
        reachable_positions: &Vec<Position>,
        mut moves: &'b mut Vec<Move<'a>>,
        visited: &mut HashSet<Position>,
    ) -> &'b Vec<Self> {
        if let Some(number) = useable_dice.number {
            if useable_dice.color != Color::Rainbow {
                Self::from_dice(
                    game,
                    useable_dice,
                    reachable_positions,
                    &useable_dice.color,
                    number,
                    &mut moves,
                    visited,
                );
            } else {
                for color in COLORS.iter() {
                    Self::from_dice(
                        game,
                        useable_dice,
                        reachable_positions,
                        color,
                        number,
                        &mut moves,
                        visited,
                    );
                }
            }
        } else {
            if useable_dice.color != Color::Rainbow {
                for number in 1..=5 {
                    Self::from_dice(
                        game,
                        useable_dice,
                        reachable_positions,
                        &useable_dice.color,
                        number,
                        &mut moves,
                        visited,
                    );
                }
            } else {
                for number in 1..=5 {
                    for color in COLORS.iter() {
                        Self::from_dice(
                            game,
                            useable_dice,
                            reachable_positions,
                            color,
                            number,
                            &mut moves,
                            visited,
                        );
                    }
                }
            }
        }
        moves
    }

    fn from_dice<'b>(
        game: &Game,
        useable_dice: &'a DiceRoll,
        reachable_positions: &Vec<Position>,
        color: &Color,
        number: u8,
        moves: &'b mut Vec<Move<'a>>,
        visited: &mut HashSet<Position>,
    ) -> &'b Vec<Move<'a>> {
        for position in reachable_positions
            .iter()
            .filter(|position| game.field_from_position(position).color == *color)
        {
            Self::from_position(game, useable_dice, *position, visited, number, color, moves);
        }
        moves
    }

    fn from_position<'b>(
        game: &Game,
        dice_roll: &'a DiceRoll,
        position: Position,
        visited: &mut HashSet<Position>,
        number: u8,
        color: &Color,
        moves: &'b mut Vec<Move<'a>>,
    ) -> &'b Vec<Self> {
        let field = game.field_from_position(&position);
        if !(field.color == *color) || field.marked {
            return moves;
        }
        if number == 1 {
            visited.insert(position);
            moves.push(Move::new(visited.clone(), dice_roll));
            visited.remove(&position);
            return moves;
        }
        visited.insert(position);
        for position in visited.iter().fold(HashSet::new(), |mut acc, position| {
            acc.extend(position.get_neighbours().iter().filter(|position| {
                !position.out_of_bounds()
                    && game.field_from_position(position).color == *color
                    && !game.field_from_position(position).marked
                    && !visited.contains(&position)
            }));
            acc
        }) {
            Self::from_position(game, dice_roll, position, visited, number - 1, color, moves);
        }
        visited.remove(&position);
        moves
    }

    pub fn best_move(game: &mut Game, mut moves: Vec<Move<'a>>, depth: u8) -> Option<Move<'a>> {
        let mut best_mv = moves.remove(moves.len() - 1);
        let mut quality = best_mv.quality(game, depth);
        for mv in moves {
            let q = mv.quality(game, depth);
            if quality < q {
                quality = q;
                best_mv = mv;
            }
        }
        // if not making a move is better
        if quality < Move::new(HashSet::new(), &DiceRoll::dummy()).quality(game, depth) {
            None
        } else {
            Some(best_mv)
        }
    }

    pub fn nice_move(game: &mut Game, mut moves: Vec<Move<'a>>, depth: u8) -> Option<Move<'a>> {
        let mut best_mv = moves.remove(moves.len() - 1);
        let mut quality = best_mv.quality_nice(game, depth);
        for mv in moves {
            let q = mv.quality_nice(game, depth);
            if quality < q {
                quality = q;
                best_mv = mv;
            }
        }
        // if not making a move is better
        if quality < Move::new(HashSet::new(), &DiceRoll::dummy()).quality_nice(game, depth) {
            None
        } else {
            Some(best_mv)
        }
    }

    fn quality(&self, game: &mut Game, depth: u8) -> f64 {
        let quality;
        let all_points = game.all_points() as f64;
        game.do_move(self);
        if depth == 0 {
            quality = all_points;
        } else {
            let mut sum = 0 as f64;
            let reachable_positions = &Position::get_reachable_positions(game);
            for dice in ALL_DICE_ROLLS {
                if dice.is_valid(game, reachable_positions) {
                    let moves = Move::from_one_dice(game, &dice);
                    if let Some(mv) = Move::best_move(game, moves, depth - 1) {
                        sum += all_points.max(mv.quality(game, depth - 1));
                    } else {
                        sum += all_points;
                    }
                } else {
                    sum += all_points;
                }
            }
            quality = sum / 36 as f64;
        }
        game.undo_move(self);
        quality
    }

    fn quality_nice(&self, game: &mut Game, depth: u8) -> f64 {
        let quality;
        game.do_move(self);
        if depth == 0 {
            quality = game.all_points() as f64;
        } else {
            let useable_dices = get_useable_dices(ZERO_RAINBOW_DICE_ROLLS.iter(), game);
            if useable_dices.is_empty() {
                quality = game.all_points() as f64;
            } else {
                let moves = Move::from_dices(game, useable_dices.iter());
                let len = moves.len() as f64;
                quality = moves
                    .iter()
                    .map(|mv| mv.quality_nice(game, depth - 1) / len)
                    .fold(0., |acc, value| acc + value)
            }
        }
        game.undo_move(self);
        quality
    }
}

pub fn get_useable_dices<'a>(
    iter: std::slice::Iter<'a, DiceRoll>,
    game: &Game,
) -> Vec<&'a DiceRoll> {
    let reachable_positions = &Position::get_reachable_positions(game);
    let useable_dices = iter.fold(Vec::new(), |mut acc, dice| {
        if dice.is_valid(game, reachable_positions) {
            acc.push(dice);
        }
        acc
    });
    useable_dices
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

#[derive(Debug, PartialEq, Eq, Hash)]
pub struct DiceRoll {
    pub color: Color,
    pub number: Option<u8>,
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
            if game.get_state().rainbows == 0
                || game.get_state().rainbows < 2 && self.number.is_none()
            {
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
                    acc || game.get_state().board.can_be_filled_with(
                        *position,
                        color,
                        number,
                        &mut HashSet::new(),
                    )
                })
        } else {
            if game.get_state().rainbows == 0
                || game.get_state().rainbows < 2 && self.color == Color::Rainbow
            {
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

    pub fn dummy() -> Self {
        Self::from_indices(0, 0)
    }

    pub fn rainbows_needed(&self) -> u8 {
        let mut rainbows = 0;
        if self.color == Color::Rainbow {
            rainbows += 1;
        }
        if self.number.is_none() {
            rainbows += 1;
        }
        rainbows
    }
}

#[derive(Debug, Hash, PartialEq, Eq, Clone, Copy)]
pub struct Position {
    pub x: u8,
    pub y: u8,
}

impl Position {
    pub fn new_usize(x: usize, y: usize) -> Self {
        Self {
            x: x as u8,
            y: y as u8,
        }
    }

    fn new(x: u8, y: u8) -> Self {
        Self { x: x, y: y }
    }

    pub fn get_reachable_positions(game: &Game) -> Vec<Self> {
        let fields = &game.get_state().board.fields;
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

#[derive(PartialEq, Debug, Clone, Copy, Hash, Eq)]
pub enum Color {
    Blue,
    Green,
    Orange,
    Rainbow,
    Red,
    Yellow,
}

impl Color {
    pub fn is_valid_board_color(&self) -> bool {
        *self == Self::Rainbow || *self == Self::Blue || *self == Self::Red || *self == Self::Green
    }
}

impl Display for Color {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Color::Blue => write!(f, "Blue"),
            Color::Green => write!(f, "Green"),
            Color::Orange => write!(f, "Orange"),
            Color::Rainbow => write!(f, "Rainbow"),
            Color::Red => write!(f, "Red"),
            Color::Yellow => write!(f, "Yellow"),
        }
    }
}

impl Game {
    pub fn new(board_color: &Color) -> Self {
        let mut game = Game {
            states: vec![State::new(board_color)],
            blocks: HashMap::new(),
        };
        for x in 0..15 {
            for y in 0..7 {
                let position = Position::new_usize(x, y);
                game.blocks
                    .insert(position, Block::from_position(&game, &position));
            }
        }
        game
    }

    pub fn get_state(&self) -> &State {
        &self.states.last().unwrap()
    }
    pub fn get_mut_state(&mut self) -> &mut State {
        self.states.last_mut().unwrap()
    }

    pub fn make_move(&mut self, mv: &Move) {
        self.push_state(self.get_state().clone());
        self.do_move(mv);
    }

    pub(crate) fn do_move(&mut self, mv: &Move<'_>) {
        self.get_mut_state().rainbows -= mv.dice_roll.rainbows_needed();
        mv.positions.iter().for_each(|position| {
            self.get_mut_state().board.fields[position.x as usize][position.y as usize].marked =
                true;
        });
        self.get_mut_state().board.update_reachable();
    }

    fn undo_move(&mut self, mv: &Move<'_>) {
        self.get_mut_state().rainbows += mv.dice_roll.rainbows_needed();
        mv.positions.iter().for_each(|position| {
            self.get_mut_state().board.fields[position.x as usize][position.y as usize].marked =
                false;
        });
        self.get_mut_state().board.update_reachable();
    }

    pub fn is_over(&self) -> bool {
        self.get_state().board.colors_finished().len() >= 2
    }

    pub fn all_points(&self) -> i8 {
        let mut points = 0;
        points += self.get_star_points();
        points += self.get_color_points_sum() as i8;
        points += self.get_column_points_sum() as i8;
        points += self.get_state().rainbows as i8;
        points
    }

    pub fn get_field(&self, x: usize, y: usize) -> &Field {
        &self.get_state().board.fields[x][y]
    }

    pub fn field_from_position(&self, position: &Position) -> &Field {
        self.get_field_u8(position.x, position.y)
    }

    pub fn get_column_points(&self) -> [u8; 15] {
        let mut points = [0; 15];
        for column in 0..15 {
            if self.get_state().board.column_finished(column) {
                points[column as usize] = self.points_from_column(column);
            }
        }
        points
    }

    pub fn get_color_points(&self, color: &Color) -> u8 {
        if self.get_state().board.color_finished(color) {
            self.points_from_color(color)
        } else {
            0
        }
    }

    pub fn get_color_points_sum(&self) -> u8 {
        let mut points = 0;
        for color in COLORS {
            if self.get_state().board.color_finished(&color) {
                points += self.points_from_color(&color);
            }
        }
        points
    }

    pub fn get_star_points(&self) -> i8 {
        let mut points = 0;
        let fields = self.get_state().board.fields;
        for x in 0..15 {
            for y in 0..7 {
                let field = fields[x][y];
                if field.star && !field.marked {
                    points -= 2;
                }
            }
        }
        points
    }

    fn get_field_u8(&self, x: u8, y: u8) -> &Field {
        &self.get_state().board.fields[x as usize][y as usize]
    }

    fn points_from_color(&self, color: &Color) -> u8 {
        if self.get_state().closed_colors.contains(color) {
            3
        } else {
            5
        }
    }

    fn get_column_points_sum(&self) -> u8 {
        let mut points = 0;
        for column in 0..15 {
            if self.get_state().board.column_finished(column) {
                points += self.points_from_column(column);
            }
        }
        points
    }

    fn points_from_column(&self, column: u8) -> u8 {
        if self.get_state().closed_columns.contains(&column) {
            // closed
            match column {
                0 => 3,
                1 => 2,
                2 => 2,
                3 => 2,
                4 => 1,
                5 => 1,
                6 => 1,
                7 => 0,
                8 => 1,
                9 => 1,
                10 => 1,
                11 => 2,
                12 => 2,
                13 => 2,
                14 => 3,
                _ => unreachable!(),
            }
        } else {
            // free
            match column {
                0 => 5,
                1 => 3,
                2 => 3,
                3 => 3,
                4 => 2,
                5 => 2,
                6 => 2,
                7 => 1,
                8 => 2,
                9 => 2,
                10 => 2,
                11 => 3,
                12 => 3,
                13 => 3,
                14 => 5,
                _ => unreachable!(),
            }
        }
    }

    fn push_state(&mut self, state: State) {
        self.states.push(state);
    }

    pub fn undo(&mut self) {
        if self.states.len() > 1 {
            self.states.pop();
        }
    }

    pub(crate) fn get_state_len(&self) -> usize {
        self.states.len()
    }
}

impl State {
    fn new(color: &Color) -> Self {
        Self {
            board: Board::new(&color),
            rainbows: 8,
            closed_colors: HashSet::new(),
            closed_columns: HashSet::new(),
        }
    }
}

impl Board {
    fn new(color: &Color) -> Self {
        let mut board = match color {
            Color::Rainbow => Self {
                fields: rainbow_field(),
            },
            Color::Red => Self {
                fields: red_field(),
            },
            Color::Blue => Self {
                fields: blue_field(),
            },
            Color::Green => Self {
                fields: green_field(),
            },
            _ => unreachable!(),
        };
        board.update_reachable();
        board
    }

    pub fn colors_finished(&self) -> Vec<Color> {
        let mut colors_finished = Vec::new();
        for color in COLORS {
            if self.color_finished(&color) {
                colors_finished.push(color);
            }
        }
        colors_finished
    }

    pub fn color_finished(&self, color: &Color) -> bool {
        for x in 0..15 {
            for y in 0..7 {
                let field = &self.fields[x][y];
                if field.color == *color && !field.marked {
                    return false;
                }
            }
        }
        true
    }

    pub fn column_finished(&self, column: u8) -> bool {
        for y in 0..7 {
            if !self.fields[column as usize][y].marked {
                return false;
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

    fn update_reachable(&mut self) {
        for x in 0..15 {
            for y in 0..7 {
                self.fields[x as usize][y as usize].reachable =
                    self.is_position_reachable(Position::new(x, y));
            }
        }
    }

    fn is_position_reachable(&self, pos: Position) -> bool {
        (pos.x == 7 && !self.fields[pos.x as usize][pos.y as usize].marked)
            || (!self.fields[pos.x as usize][pos.y as usize].marked
                && pos
                    .get_neighbours()
                    .iter()
                    .filter(|pos| !pos.out_of_bounds())
                    .any(|pos| self.fields[pos.x as usize][pos.y as usize].marked))
    }
}

pub const ALL_DICE_ROLLS: [DiceRoll; 36] = [
    DiceRoll {
        color: Color::Green,
        number: Some(1),
    },
    DiceRoll {
        color: Color::Green,
        number: Some(2),
    },
    DiceRoll {
        color: Color::Green,
        number: Some(3),
    },
    DiceRoll {
        color: Color::Green,
        number: Some(4),
    },
    DiceRoll {
        color: Color::Green,
        number: Some(5),
    },
    DiceRoll {
        color: Color::Green,
        number: None,
    },
    DiceRoll {
        color: Color::Yellow,
        number: Some(1),
    },
    DiceRoll {
        color: Color::Yellow,
        number: Some(2),
    },
    DiceRoll {
        color: Color::Yellow,
        number: Some(3),
    },
    DiceRoll {
        color: Color::Yellow,
        number: Some(4),
    },
    DiceRoll {
        color: Color::Yellow,
        number: Some(5),
    },
    DiceRoll {
        color: Color::Yellow,
        number: None,
    },
    DiceRoll {
        color: Color::Blue,
        number: Some(1),
    },
    DiceRoll {
        color: Color::Blue,
        number: Some(2),
    },
    DiceRoll {
        color: Color::Blue,
        number: Some(3),
    },
    DiceRoll {
        color: Color::Blue,
        number: Some(4),
    },
    DiceRoll {
        color: Color::Blue,
        number: Some(5),
    },
    DiceRoll {
        color: Color::Blue,
        number: None,
    },
    DiceRoll {
        color: Color::Red,
        number: Some(1),
    },
    DiceRoll {
        color: Color::Red,
        number: Some(2),
    },
    DiceRoll {
        color: Color::Red,
        number: Some(3),
    },
    DiceRoll {
        color: Color::Red,
        number: Some(4),
    },
    DiceRoll {
        color: Color::Red,
        number: Some(5),
    },
    DiceRoll {
        color: Color::Red,
        number: None,
    },
    DiceRoll {
        color: Color::Orange,
        number: Some(1),
    },
    DiceRoll {
        color: Color::Orange,
        number: Some(2),
    },
    DiceRoll {
        color: Color::Orange,
        number: Some(3),
    },
    DiceRoll {
        color: Color::Orange,
        number: Some(4),
    },
    DiceRoll {
        color: Color::Orange,
        number: Some(5),
    },
    DiceRoll {
        color: Color::Orange,
        number: None,
    },
    DiceRoll {
        color: Color::Rainbow,
        number: Some(1),
    },
    DiceRoll {
        color: Color::Rainbow,
        number: Some(2),
    },
    DiceRoll {
        color: Color::Rainbow,
        number: Some(3),
    },
    DiceRoll {
        color: Color::Rainbow,
        number: Some(4),
    },
    DiceRoll {
        color: Color::Rainbow,
        number: Some(5),
    },
    DiceRoll {
        color: Color::Rainbow,
        number: None,
    },
];

const ZERO_RAINBOW_DICE_ROLLS: [DiceRoll; 25] = [
    DiceRoll {
        color: Color::Green,
        number: Some(1),
    },
    DiceRoll {
        color: Color::Green,
        number: Some(2),
    },
    DiceRoll {
        color: Color::Green,
        number: Some(3),
    },
    DiceRoll {
        color: Color::Green,
        number: Some(4),
    },
    DiceRoll {
        color: Color::Green,
        number: Some(5),
    },
    DiceRoll {
        color: Color::Yellow,
        number: Some(1),
    },
    DiceRoll {
        color: Color::Yellow,
        number: Some(2),
    },
    DiceRoll {
        color: Color::Yellow,
        number: Some(3),
    },
    DiceRoll {
        color: Color::Yellow,
        number: Some(4),
    },
    DiceRoll {
        color: Color::Yellow,
        number: Some(5),
    },
    DiceRoll {
        color: Color::Blue,
        number: Some(1),
    },
    DiceRoll {
        color: Color::Blue,
        number: Some(2),
    },
    DiceRoll {
        color: Color::Blue,
        number: Some(3),
    },
    DiceRoll {
        color: Color::Blue,
        number: Some(4),
    },
    DiceRoll {
        color: Color::Blue,
        number: Some(5),
    },
    DiceRoll {
        color: Color::Red,
        number: Some(1),
    },
    DiceRoll {
        color: Color::Red,
        number: Some(2),
    },
    DiceRoll {
        color: Color::Red,
        number: Some(3),
    },
    DiceRoll {
        color: Color::Red,
        number: Some(4),
    },
    DiceRoll {
        color: Color::Red,
        number: Some(5),
    },
    DiceRoll {
        color: Color::Orange,
        number: Some(1),
    },
    DiceRoll {
        color: Color::Orange,
        number: Some(2),
    },
    DiceRoll {
        color: Color::Orange,
        number: Some(3),
    },
    DiceRoll {
        color: Color::Orange,
        number: Some(4),
    },
    DiceRoll {
        color: Color::Orange,
        number: Some(5),
    },
];

const RAINBOW_FIELD: &'static str = "gggyyyyGbbbOyyyogYgYyoorBbooggBgrgggGrrryyoggbrrgoObbggyyoRbroooorbbooorrrrrBbRrrryYoRbbbOyybbbbryyyggGoo";
const RED_FIELD: &'static str = "gGooOrrrYbbbbbrrooygGbyyyGooOrBbbRggByrrrogoobbrrrggOoRyggggbrrbbbobboyyyyBoyggboogbooYRryyyYgyyygggorrry";
const BLUE_FIELD: &'static str = "rrggyyYggrrrrooOrrBbGyggRgYroobOobgggroggggGybbooogrrooooBbygbbrrrbBbbObyyGggYyrbbyyybboybyyyyRoooRyyborr";
const GREEN_FIELD: &'static str = "OgbbrrrgggYyyrrggggrygRggryyrybboGyyGbrrrrooybooooggbbbboRoobROrboooBYoorYOrrrrbbbyyyoBgggyyyyGByyooggbbb";

pub fn rainbow_field() -> [[Field; 7]; 15] {
    field(RAINBOW_FIELD)
}

pub fn red_field() -> [[Field; 7]; 15] {
    field(RED_FIELD)
}

pub fn blue_field() -> [[Field; 7]; 15] {
    field(BLUE_FIELD)
}

pub fn green_field() -> [[Field; 7]; 15] {
    field(GREEN_FIELD)
}

fn field(string: &str) -> [[Field; 7]; 15] {
    let mut chars_iter = string.chars();
    let mut field: [[Field; 7]; 15] = [[Field {
        color: Color::Rainbow,
        star: false,
        marked: false,
        reachable: false,
    }; 7]; 15];
    for y in 0..7 {
        for x in 0..15 {
            if let Some(c) = chars_iter.next() {
                let color;
                let star;
                match c {
                    'g' => {
                        color = Color::Green;
                        star = false
                    }
                    'G' => {
                        color = Color::Green;
                        star = true;
                    }
                    'y' => {
                        color = Color::Yellow;
                        star = false;
                    }
                    'Y' => {
                        color = Color::Yellow;
                        star = true;
                    }
                    'b' => {
                        color = Color::Blue;
                        star = false;
                    }
                    'B' => {
                        color = Color::Blue;
                        star = true;
                    }
                    'r' => {
                        color = Color::Red;
                        star = false;
                    }
                    'R' => {
                        color = Color::Red;
                        star = true;
                    }
                    'o' => {
                        color = Color::Orange;
                        star = false;
                    }
                    'O' => {
                        color = Color::Orange;
                        star = true;
                    }
                    _ => panic!("invalid string for field"),
                }
                field[x][y] = Field::new(color, star)
            }
        }
    }
    field
}
