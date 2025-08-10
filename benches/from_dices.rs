use again::game::correct;
use again::game::{ALL_DICE_ROLLS, COLORS, DiceRoll, Game, Move};
use criterion::{BenchmarkId, Criterion, criterion_main};
use std::hint::black_box;

fn bench_from_dices(c: &mut Criterion) {
    let mut group = c.benchmark_group("from_dices");
    group.bench_function(BenchmarkId::new("game", 0), |b| {
        b.iter(|| {
            for board_color in black_box(COLORS.iter().filter(|color| color.is_valid_board_color()))
            {
                Move::from_dices(
                    black_box(&Game::new(board_color)),
                    black_box(ALL_DICE_ROLLS.iter().collect::<Vec<&DiceRoll>>().iter()),
                );
            }
        })
    });
    group.bench_function(BenchmarkId::new("correct", 0), |b| {
        b.iter(|| {
            for board_color in black_box(
                correct::COLORS
                    .iter()
                    .filter(|color| color.is_valid_board_color()),
            ) {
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

criterion::criterion_group! {
    name = benches;
    config = criterion::Criterion::default().sample_size(50);
    targets = bench_from_dices
}
criterion_main!(benches);
