use again::game::{ALL_DICE_ROLLS, Color, Game, Move};
use again::game::{correct, get_useable_dices};
use criterion::{BenchmarkId, Criterion, criterion_main};
use std::hint::black_box;

fn bench_best_move(c: &mut Criterion) {
    let mut group = c.benchmark_group("best_move");
    group.bench_function(BenchmarkId::new("game", 0), |b| {
        b.iter_with_setup(
            || {
                let game = black_box(Game::new(&Color::Rainbow));
                let moves = black_box(Move::from_dices(
                    &game,
                    get_useable_dices(ALL_DICE_ROLLS.iter(), &game).iter(),
                ));
                black_box((game, moves))
            },
            |(mut game, moves)| {
                let _best_move = black_box(Move::best_move(&mut game, moves));
            },
        )
    });
    group.bench_function(BenchmarkId::new("correct", 0), |b| {
        b.iter_with_setup(
            || {
                let game = black_box(correct::Game::new(&correct::Color::Rainbow));
                let moves = black_box(correct::Move::from_dices(
                    &game,
                    correct::get_useable_dices(correct::ALL_DICE_ROLLS.iter(), &game).iter(),
                ));
                black_box((game, moves))
            },
            |(mut game, moves)| {
                let _best_move = black_box(correct::Move::best_move(&mut game, moves));
            },
        )
    });
}

criterion::criterion_group! {
    name = benches;
    config = criterion::Criterion::default();
    targets = bench_best_move
}
criterion_main!(benches);
