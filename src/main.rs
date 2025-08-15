use again::{bench_solo_game, play_game, simulate_solo_game};

fn main() {
    if let Some(option) = std::env::args().skip(1).next() {
        if option.contains('s') {
            simulate_solo_game(2);
        }
        if option.contains('b') {
            bench_solo_game(2);
        }
    } else {
        play_game(2);
    }
}
