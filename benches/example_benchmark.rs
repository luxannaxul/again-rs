use again::game::*; // Die Funktion, die du aus game.rs benchmarken möchtest
use criterion::{Criterion, criterion_group, criterion_main};
use std::hint::black_box; // Die Funktion, die du aus correct.rs benchmarken möchtest

const DICE_REF: &'static DiceRoll = black_box(&DiceRoll {
    color: Color::Blue,
    number: Some(1),
});

// Benchmark für die Funktion aus game.rs
fn benchmark_game_function(c: &mut Criterion) {
    c.bench_function("game_function_benchmark", |b| {
        b.iter(|| {
            Move::from_dices(
                black_box(&Game::new(&Color::Green)),
                black_box([DICE_REF].iter()),
            )
        })
    });
}

// Benchmark für die Funktion aus correct.rs
// fn benchmark_correct_function(c: &mut Criterion) {
//     c.bench_function("correct_function_benchmark", |b| {
//         b.iter(|| function_from_correct(std::hint::black_box(42))) // Ersetze dies mit der richtigen Funktion
//     });
// }

criterion_group!(
    benches,
    benchmark_game_function, /*benchmark_correct_function*/
);
criterion_main!(benches);
