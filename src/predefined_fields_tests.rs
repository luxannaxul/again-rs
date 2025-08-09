use crate::{
    game::{Color, Field},
    predefined_fields::rainbow_field,
};

#[test]
fn rainbow_field_stars() {
    let board = rainbow_field();
    for x in 0..15 {
        for y in 0..7 {
            check_star(0, 2, &board, x, y);
            check_star(1, 5, &board, x, y);
            check_star(2, 1, &board, x, y);
            check_star(3, 5, &board, x, y);
            check_star(4, 1, &board, x, y);
            check_star(5, 3, &board, x, y);
            check_star(6, 2, &board, x, y);
            check_star(7, 0, &board, x, y);
            check_star(8, 5, &board, x, y);
            check_star(9, 1, &board, x, y);
            check_star(10, 5, &board, x, y);
            check_star(11, 0, &board, x, y);
            check_star(12, 6, &board, x, y);
            check_star(13, 3, &board, x, y);
            check_star(14, 5, &board, x, y);
        }
    }
}

#[test]
fn rainbow_field_colors() {
    let board = rainbow_field();
    assert!(board[5][5].color == Color::Red);
    assert!(board[9][2].color == Color::Red);
    assert!(board[0][2].color == Color::Blue);
    assert!(board[7][0].color == Color::Green);
    assert!(board[13][5].color == Color::Blue);
    assert!(board[14][0].color == Color::Yellow);
}

fn check_star(real_x: usize, real_y: usize, board: &[[Field; 7]; 15], x: usize, y: usize) {
    if x == real_x {
        if y == real_y {
            assert!(board[x][y].star);
        } else {
            assert!(!board[x][y].star);
        }
    }
}
