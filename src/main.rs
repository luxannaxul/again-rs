use again::{bench_solo_game, play_game, simulate_solo_game};

fn main() {
    let depth = 3;
    if let Some(option) = std::env::args().skip(1).next() {
        if option.contains('s') {
            simulate_solo_game(depth);
        }
        if option.contains('b') {
            bench_solo_game(depth);
        }
    } else {
        play_game(depth);
    }
}
