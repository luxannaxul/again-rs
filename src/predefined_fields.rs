use crate::game::{Color, Field};

pub const RAINBOW_FIELD: [[Field; 7]; 15] = [
    // A
    [
        Field {
            color: Color::Green,
            star: false,
            marked: false,
            reachable: false,
        },
        Field {
            color: Color::Orange,
            star: false,
            marked: false,
            reachable: false,
        },
        Field {
            color: Color::Blue,
            star: true,
            marked: false,
            reachable: false,
        },
        Field {
            color: Color::Blue,
            star: false,
            marked: false,
            reachable: false,
        },
        Field {
            color: Color::Red,
            star: false,
            marked: false,
            reachable: false,
        },
        Field {
            color: Color::Red,
            star: false,
            marked: false,
            reachable: false,
        },
        Field {
            color: Color::Yellow,
            star: false,
            marked: false,
            reachable: false,
        },
    ],
    // B
    [
        Field {
            color: Color::Green,
            star: false,
            marked: false,
            reachable: false,
        },
        Field {
            color: Color::Green,
            star: false,
            marked: false,
            reachable: false,
        },
        Field {
            color: Color::Green,
            star: false,
            marked: false,
            reachable: false,
        },
        Field {
            color: Color::Red,
            star: false,
            marked: false,
            reachable: false,
        },
        Field {
            color: Color::Orange,
            star: false,
            marked: false,
            reachable: false,
        },
        Field {
            color: Color::Blue,
            star: true,
            marked: false,
            reachable: false,
        },
        Field {
            color: Color::Yellow,
            star: false,
            marked: false,
            reachable: false,
        },
    ],
    // C
    [
        Field {
            color: Color::Green,
            star: false,
            marked: false,
            reachable: false,
        },
        Field {
            color: Color::Yellow,
            star: true,
            marked: false,
            reachable: false,
        },
        Field {
            color: Color::Red,
            star: false,
            marked: false,
            reachable: false,
        },
        Field {
            color: Color::Red,
            star: false,
            marked: false,
            reachable: false,
        },
        Field {
            color: Color::Orange,
            star: false,
            marked: false,
            reachable: false,
        },
        Field {
            color: Color::Blue,
            star: false,
            marked: false,
            reachable: false,
        },
        Field {
            color: Color::Blue,
            star: false,
            marked: false,
            reachable: false,
        },
    ],
    // D
    [
        Field {
            color: Color::Yellow,
            star: false,
            marked: false,
            reachable: false,
        },
        Field {
            color: Color::Green,
            star: false,
            marked: false,
            reachable: false,
        },
        Field {
            color: Color::Green,
            star: false,
            marked: false,
            reachable: false,
        },
        Field {
            color: Color::Green,
            star: false,
            marked: false,
            reachable: false,
        },
        Field {
            color: Color::Orange,
            star: false,
            marked: false,
            reachable: false,
        },
        Field {
            color: Color::Red,
            star: true,
            marked: false,
            reachable: false,
        },
        Field {
            color: Color::Blue,
            star: false,
            marked: false,
            reachable: false,
        },
    ],
    // E
    [
        Field {
            color: Color::Yellow,
            star: false,
            marked: false,
            reachable: false,
        },
        Field {
            color: Color::Yellow,
            star: true,
            marked: false,
            reachable: false,
        },
        Field {
            color: Color::Green,
            star: false,
            marked: false,
            reachable: false,
        },
        Field {
            color: Color::Orange,
            star: false,
            marked: false,
            reachable: false,
        },
        Field {
            color: Color::Orange,
            star: false,
            marked: false,
            reachable: false,
        },
        Field {
            color: Color::Red,
            star: false,
            marked: false,
            reachable: false,
        },
        Field {
            color: Color::Blue,
            star: false,
            marked: false,
            reachable: false,
        },
    ],
    // F
    [
        Field {
            color: Color::Yellow,
            star: false,
            marked: false,
            reachable: false,
        },
        Field {
            color: Color::Yellow,
            star: false,
            marked: false,
            reachable: false,
        },
        Field {
            color: Color::Green,
            star: false,
            marked: false,
            reachable: false,
        },
        Field {
            color: Color::Orange,
            star: true,
            marked: false,
            reachable: false,
        },
        Field {
            color: Color::Red,
            star: false,
            marked: false,
            reachable: false,
        },
        Field {
            color: Color::Red,
            star: false,
            marked: false,
            reachable: false,
        },
        Field {
            color: Color::Blue,
            star: false,
            marked: false,
            reachable: false,
        },
    ],
    // G
    [
        Field {
            color: Color::Yellow,
            star: false,
            marked: false,
            reachable: false,
        },
        Field {
            color: Color::Orange,
            star: false,
            marked: false,
            reachable: false,
        },
        Field {
            color: Color::Green,
            star: true,
            marked: false,
            reachable: false,
        },
        Field {
            color: Color::Blue,
            star: false,
            marked: false,
            reachable: false,
        },
        Field {
            color: Color::Blue,
            star: false,
            marked: false,
            reachable: false,
        },
        Field {
            color: Color::Red,
            star: false,
            marked: false,
            reachable: false,
        },
        Field {
            color: Color::Red,
            star: false,
            marked: false,
            reachable: false,
        },
    ],
    // H
    [
        Field {
            color: Color::Green,
            star: true,
            marked: false,
            reachable: false,
        },
        Field {
            color: Color::Orange,
            star: false,
            marked: false,
            reachable: false,
        },
        Field {
            color: Color::Red,
            star: false,
            marked: false,
            reachable: false,
        },
        Field {
            color: Color::Blue,
            star: false,
            marked: false,
            reachable: false,
        },
        Field {
            color: Color::Blue,
            star: false,
            marked: false,
            reachable: false,
        },
        Field {
            color: Color::Yellow,
            star: false,
            marked: false,
            reachable: false,
        },
        Field {
            color: Color::Yellow,
            star: false,
            marked: false,
            reachable: false,
        },
    ],
    // I
    [
        Field {
            color: Color::Blue,
            star: false,
            marked: false,
            reachable: false,
        },
        Field {
            color: Color::Red,
            star: false,
            marked: false,
            reachable: false,
        },
        Field {
            color: Color::Red,
            star: false,
            marked: false,
            reachable: false,
        },
        Field {
            color: Color::Green,
            star: false,
            marked: false,
            reachable: false,
        },
        Field {
            color: Color::Orange,
            star: false,
            marked: false,
            reachable: false,
        },
        Field {
            color: Color::Yellow,
            star: true,
            marked: false,
            reachable: false,
        },
        Field {
            color: Color::Yellow,
            star: false,
            marked: false,
            reachable: false,
        },
    ],
    // J
    [
        Field {
            color: Color::Blue,
            star: false,
            marked: false,
            reachable: false,
        },
        Field {
            color: Color::Blue,
            star: true,
            marked: false,
            reachable: false,
        },
        Field {
            color: Color::Red,
            star: false,
            marked: false,
            reachable: false,
        },
        Field {
            color: Color::Green,
            star: false,
            marked: false,
            reachable: false,
        },
        Field {
            color: Color::Orange,
            star: false,
            marked: false,
            reachable: false,
        },
        Field {
            color: Color::Orange,
            star: false,
            marked: false,
            reachable: false,
        },
        Field {
            color: Color::Yellow,
            star: false,
            marked: false,
            reachable: false,
        },
    ],
    // K
    [
        Field {
            color: Color::Blue,
            star: false,
            marked: false,
            reachable: false,
        },
        Field {
            color: Color::Blue,
            star: false,
            marked: false,
            reachable: false,
        },
        Field {
            color: Color::Yellow,
            star: false,
            marked: false,
            reachable: false,
        },
        Field {
            color: Color::Yellow,
            star: false,
            marked: false,
            reachable: false,
        },
        Field {
            color: Color::Orange,
            star: false,
            marked: false,
            reachable: false,
        },
        Field {
            color: Color::Red,
            star: true,
            marked: false,
            reachable: false,
        },
        Field {
            color: Color::Green,
            star: false,
            marked: false,
            reachable: false,
        },
    ],
    // L
    [
        Field {
            color: Color::Orange,
            star: true,
            marked: false,
            reachable: false,
        },
        Field {
            color: Color::Orange,
            star: false,
            marked: false,
            reachable: false,
        },
        Field {
            color: Color::Yellow,
            star: false,
            marked: false,
            reachable: false,
        },
        Field {
            color: Color::Yellow,
            star: false,
            marked: false,
            reachable: false,
        },
        Field {
            color: Color::Red,
            star: false,
            marked: false,
            reachable: false,
        },
        Field {
            color: Color::Blue,
            star: false,
            marked: false,
            reachable: false,
        },
        Field {
            color: Color::Green,
            star: false,
            marked: false,
            reachable: false,
        },
    ],
    // M
    [
        Field {
            color: Color::Yellow,
            star: false,
            marked: false,
            reachable: false,
        },
        Field {
            color: Color::Orange,
            star: false,
            marked: false,
            reachable: false,
        },
        Field {
            color: Color::Orange,
            star: false,
            marked: false,
            reachable: false,
        },
        Field {
            color: Color::Orange,
            star: false,
            marked: false,
            reachable: false,
        },
        Field {
            color: Color::Red,
            star: false,
            marked: false,
            reachable: false,
        },
        Field {
            color: Color::Blue,
            star: false,
            marked: false,
            reachable: false,
        },
        Field {
            color: Color::Green,
            star: true,
            marked: false,
            reachable: false,
        },
    ],
    // N
    [
        Field {
            color: Color::Yellow,
            star: false,
            marked: false,
            reachable: false,
        },
        Field {
            color: Color::Green,
            star: false,
            marked: false,
            reachable: false,
        },
        Field {
            color: Color::Green,
            star: false,
            marked: false,
            reachable: false,
        },
        Field {
            color: Color::Red,
            star: true,
            marked: false,
            reachable: false,
        },
        Field {
            color: Color::Red,
            star: false,
            marked: false,
            reachable: false,
        },
        Field {
            color: Color::Blue,
            star: false,
            marked: false,
            reachable: false,
        },
        Field {
            color: Color::Orange,
            star: false,
            marked: false,
            reachable: false,
        },
    ],
    // O
    [
        Field {
            color: Color::Yellow,
            star: false,
            marked: false,
            reachable: false,
        },
        Field {
            color: Color::Green,
            star: false,
            marked: false,
            reachable: false,
        },
        Field {
            color: Color::Green,
            star: false,
            marked: false,
            reachable: false,
        },
        Field {
            color: Color::Blue,
            star: false,
            marked: false,
            reachable: false,
        },
        Field {
            color: Color::Red,
            star: false,
            marked: false,
            reachable: false,
        },
        Field {
            color: Color::Orange,
            star: true,
            marked: false,
            reachable: false,
        },
        Field {
            color: Color::Orange,
            star: false,
            marked: false,
            reachable: false,
        },
    ],
];
