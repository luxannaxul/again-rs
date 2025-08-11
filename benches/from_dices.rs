use again::game::correct;
use again::game::{ALL_DICE_ROLLS, COLORS, DiceRoll, Game, Move};
use criterion::{BenchmarkId, Criterion, criterion_main};
use std::hint::black_box;

fn bench_from_dices(c: &mut Criterion) {
    let mut group = c.benchmark_group("from_dices");
    for board_color in black_box(COLORS.iter().filter(|color| color.is_valid_board_color())) {
        group.bench_function(BenchmarkId::new("game", board_color), |b| {
            b.iter_with_setup(
                || black_box(Game::new(board_color)),
                |game| {
                    Move::from_dices(
                        black_box(&game),
                        black_box(ALL_DICE_ROLLS.iter().collect::<Vec<&DiceRoll>>().iter()),
                    );
                },
            )
        });
    }
    for board_color in black_box(
        correct::COLORS
            .iter()
            .filter(|color| color.is_valid_board_color()),
    ) {
        group.bench_function(BenchmarkId::new("correct", board_color), |b| {
            b.iter_with_setup(
                || black_box(correct::Game::new(board_color)),
                |game| {
                    correct::Move::from_dices(
                        black_box(&game),
                        black_box(
                            correct::ALL_DICE_ROLLS
                                .iter()
                                .collect::<Vec<&correct::DiceRoll>>()
                                .iter(),
                        ),
                    );
                },
            )
        });
    }
}

criterion::criterion_group! {
    name = benches;
    config = criterion::Criterion::default().sample_size(50);
    targets = bench_from_dices
}
criterion_main!(benches);
