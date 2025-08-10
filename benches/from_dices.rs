use again::game::correct;
use again::game::{ALL_DICE_ROLLS, COLORS, DiceRoll, Game, Move};
use criterion::{Criterion, criterion_group, criterion_main};
use std::hint::black_box;

fn game(c: &mut Criterion) {
    c.bench_function("game from_dices", |b| {
        b.iter(|| {
            for board_color in COLORS.iter().filter(|color| color.is_valid_board_color()) {
                Move::from_dices(
                    black_box(&Game::new(board_color)),
                    black_box(ALL_DICE_ROLLS.iter().collect::<Vec<&DiceRoll>>().iter()),
                );
            }
        })
    });
}

fn from_dices() {
    for board_color in COLORS.iter().filter(|color| color.is_valid_board_color()) {
        Move::from_dices(
            black_box(&Game::new(board_color)),
            black_box(ALL_DICE_ROLLS.iter().collect::<Vec<&DiceRoll>>().iter()),
        );
    }
}

fn correct(c: &mut Criterion) {
    c.bench_function("correct from_dices", |b| {
        b.iter(|| {
            for board_color in correct::COLORS
                .iter()
                .filter(|color| color.is_valid_board_color())
            {
                correct::Move::from_dices(
                    black_box(&correct::Game::new(board_color)),
                    black_box(
                        correct::ALL_DICE_ROLLS
                            .iter()
                            .collect::<Vec<&correct::DiceRoll>>()
                            .iter(),
                    ),
                );
            }
        })
    });
}

// fn bench_from_dices(c: &mut Criterion) {
//     let group = c.benchmark_group("from_dices");
//     group.bench_function();
// }

criterion_group!(benches, game, correct);
criterion_main!(benches);
