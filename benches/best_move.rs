use again::game::{ALL_DICE_ROLLS, Color, Game, Move};
use again::game::{correct, get_useable_dices};
use criterion::{BenchmarkId, Criterion, criterion_main};
use std::hint::black_box;

const MIN_DEPTH: u8 = 2;
const MAX_DEPTH: u8 = 4;

fn bench_best_move(c: &mut Criterion) {
    let mut group = c.benchmark_group("best_move");
    for depth in MIN_DEPTH..=MAX_DEPTH {
        group.bench_with_input(BenchmarkId::new("game", depth), &depth, |b, depth| {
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
                    let _best_move = black_box(Move::best_move(&mut game, moves, *depth));
                },
            )
        });
        group.bench_with_input(BenchmarkId::new("correct", depth), &depth, |b, depth| {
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
                    let _best_move = black_box(correct::Move::best_move(&mut game, moves, *depth));
                },
            )
        });
    }
}

criterion::criterion_group! {
    name = benches;
    config = criterion::Criterion::default().sample_size(10);
    targets = bench_best_move
}
criterion_main!(benches);
