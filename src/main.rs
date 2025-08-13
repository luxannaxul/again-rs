use again::{play_game, simulate_solo_game};

fn main() {
    if std::env::args().len() == 1 {
        play_game(4);
    } else {
        simulate_solo_game(4);
    }
}
