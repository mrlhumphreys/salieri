pub const ID_COORDINATE_MAP: [(i8, i8); 51] = [
    (10, 10),

    (1, 0),
    (3, 0),
    (5, 0),
    (7, 0),
    (9, 0),

    (0, 1),
    (2, 1),
    (4, 1),
    (6, 1),
    (8, 1),

    (1, 2),
    (3, 2),
    (5, 2),
    (7, 2),
    (9, 2),

    (0, 3),
    (2, 3),
    (4, 3),
    (6, 3),
    (8, 3),

    (1, 4),
    (3, 4),
    (5, 4),
    (7, 4),
    (9, 4),

    (0, 5),
    (2, 5),
    (4, 5),
    (6, 5),
    (8, 5),

    (1, 6),
    (3, 6),
    (5, 6),
    (7, 6),
    (9, 6),

    (0, 7),
    (2, 7),
    (4, 7),
    (6, 7),
    (8, 7),

    (1, 8),
    (3, 8),
    (5, 8),
    (7, 8),
    (9, 8),

    (0, 9),
    (2, 9),
    (4, 9),
    (6, 9),
    (8, 9)
];

//     0 1 2 3 4 5 6 7 8 9
// 0:   01  02  03  04  05 :9
// 1: 06  07  08  09  10   :8
// 2:   11  12  13  14  15 :7
// 3: 16  17  18  19  20   :6
// 4:   21  22  23  24  25 :5
// 5: 26  27  28  29  30   :4
// 6:   31  32  33  34  35 :3
// 7: 36  37  38  39  40   :2
// 8:   41  42  43  44  45 :1
// 9: 46  47  48  49  50   :0
//     9 8 7 6 5 4 3 2 1 0
pub fn point_to_id(point: (i8, i8)) -> i8 {
    match point {
        (1, 0) => 1,
        (3, 0) => 2,
        (5, 0) => 3,
        (7, 0) => 4,
        (9, 0) => 5,

        (0, 1) => 6,
        (2, 1) => 7,
        (4, 1) => 8,
        (6, 1) => 9,
        (8, 1) => 10,

        (1, 2) => 11,
        (3, 2) => 12,
        (5, 2) => 13,
        (7, 2) => 14,
        (9, 2) => 15,

        (0, 3) => 16,
        (2, 3) => 17,
        (4, 3) => 18,
        (6, 3) => 19,
        (8, 3) => 20,

        (1, 4) => 21,
        (3, 4) => 22,
        (5, 4) => 23,
        (7, 4) => 24,
        (9, 4) => 25,

        (0, 5) => 26,
        (2, 5) => 27,
        (4, 5) => 28,
        (6, 5) => 29,
        (8, 5) => 30,

        (1, 6) => 31,
        (3, 6) => 32,
        (5, 6) => 33,
        (7, 6) => 34,
        (9, 6) => 35,

        (0, 7) => 36,
        (2, 7) => 37,
        (4, 7) => 38,
        (6, 7) => 39,
        (8, 7) => 40,

        (1, 8) => 41,
        (3, 8) => 42,
        (5, 8) => 43,
        (7, 8) => 44,
        (9, 8) => 45,

        (0, 9) => 46,
        (2, 9) => 47,
        (4, 9) => 48,
        (6, 9) => 49,
        (8, 9) => 50,

        _ => 0
    }
}

pub fn add(a: (i8, i8), b: (i8, i8)) -> (i8, i8) {
    (a.0 + b.0, a.1 + b.1)
}

pub fn potential_jump_points(point: (i8, i8), king: bool) -> Vec<(i8, i8)> {
    if king {
        vec![
            (point.0 - 2, point.1 - 2),
            (point.0 - 2, point.1 + 2),
            (point.0 + 2, point.1 - 2),
            (point.0 + 2, point.1 + 2),

            (point.0 - 3, point.1 - 3),
            (point.0 - 3, point.1 + 3),
            (point.0 + 3, point.1 - 3),
            (point.0 + 3, point.1 + 3),

            (point.0 - 4, point.1 - 4),
            (point.0 - 4, point.1 + 4),
            (point.0 + 4, point.1 - 4),
            (point.0 + 4, point.1 + 4),

            (point.0 - 5, point.1 - 5),
            (point.0 - 5, point.1 + 5),
            (point.0 + 5, point.1 - 5),
            (point.0 + 5, point.1 + 5),

            (point.0 - 6, point.1 - 6),
            (point.0 - 6, point.1 + 6),
            (point.0 + 6, point.1 - 6),
            (point.0 + 6, point.1 + 6),

            (point.0 - 7, point.1 - 7),
            (point.0 - 7, point.1 + 7),
            (point.0 + 7, point.1 - 7),
            (point.0 + 7, point.1 + 7),

            (point.0 - 8, point.1 - 8),
            (point.0 - 8, point.1 + 8),
            (point.0 + 8, point.1 - 8),
            (point.0 + 8, point.1 + 8),

            (point.0 - 9, point.1 - 9),
            (point.0 - 9, point.1 + 9),
            (point.0 + 9, point.1 - 9),
            (point.0 + 9, point.1 + 9)
        ]
    } else {
        vec![
            (point.0 - 2, point.1 - 2),
            (point.0 - 2, point.1 + 2),
            (point.0 + 2, point.1 - 2),
            (point.0 + 2, point.1 + 2)
        ]
    }
}

pub fn potential_move_points(point: (i8, i8), player_number: i8, king: bool) -> Vec<(i8, i8)> {
    if king {
        vec![
            (point.0 - 1, point.1 - 1),
            (point.0 - 1, point.1 + 1),
            (point.0 + 1, point.1 - 1),
            (point.0 + 1, point.1 + 1),

            (point.0 - 2, point.1 - 2),
            (point.0 - 2, point.1 + 2),
            (point.0 + 2, point.1 - 2),
            (point.0 + 2, point.1 + 2),

            (point.0 - 3, point.1 - 3),
            (point.0 - 3, point.1 + 3),
            (point.0 + 3, point.1 - 3),
            (point.0 + 3, point.1 + 3),

            (point.0 - 4, point.1 - 4),
            (point.0 - 4, point.1 + 4),
            (point.0 + 4, point.1 - 4),
            (point.0 + 4, point.1 + 4),

            (point.0 - 5, point.1 - 5),
            (point.0 - 5, point.1 + 5),
            (point.0 + 5, point.1 - 5),
            (point.0 + 5, point.1 + 5),

            (point.0 - 6, point.1 - 6),
            (point.0 - 6, point.1 + 6),
            (point.0 + 6, point.1 - 6),
            (point.0 + 6, point.1 + 6),

            (point.0 - 7, point.1 - 7),
            (point.0 - 7, point.1 + 7),
            (point.0 + 7, point.1 - 7),
            (point.0 + 7, point.1 + 7),

            (point.0 - 8, point.1 - 8),
            (point.0 - 8, point.1 + 8),
            (point.0 + 8, point.1 - 8),
            (point.0 + 8, point.1 + 8),

            (point.0 - 9, point.1 - 9),
            (point.0 - 9, point.1 + 9),
            (point.0 + 9, point.1 - 9),
            (point.0 + 9, point.1 + 9),
        ]
    } else {
        if player_number == 2 {
            vec![
                (point.0 - 1, point.1 + 1),
                (point.0 + 1, point.1 + 1)
            ]
        } else {
            vec![
                (point.0 - 1, point.1 - 1),
                (point.0 + 1, point.1 - 1)
            ]
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn add_test() {
        let a = (1, 1);
        let b = (-1, 0);
        let result = add(a, b);
        assert_eq!(result, (0, 1));
    }

    #[test]
    fn potential_move_points_player_one_test() {
        let player_number = 1;
        let king = false;
        let point = (4, 4);
        let expected = vec![
            (3, 3),
            (5, 3)
        ];
        let result = potential_move_points(point, player_number, king);
        assert_eq!(result, expected);
    }

    #[test]
    fn potential_move_points_player_two_test() {
        let player_number = 2;
        let king = false;
        let point = (4, 4);
        let expected = vec![
            (3, 5),
            (5, 5)
        ];
        let result = potential_move_points(point, player_number, king);
        assert_eq!(result, expected);
    }

    #[test]
    fn potential_move_points_king_test() {
        let player_number = 1;
        let king = true;
        let point = (4, 4);
        let expected = vec![
            (3, 3),
            (3, 5),
            (5, 3),
            (5, 5),

            (2, 2),
            (2, 6),
            (6, 2),
            (6, 6),

            (1, 1),
            (1, 7),
            (7, 1),
            (7, 7),

            (0, 0),
            (0, 8),
            (8, 0),
            (8, 8),

            (-1, -1),
            (-1, 9),
            (9, -1),
            (9, 9),

            (-2, -2),
            (-2, 10),
            (10, -2),
            (10, 10),

            (-3, -3),
            (-3, 11),
            (11, -3),
            (11, 11),

            (-4, -4),
            (-4, 12),
            (12, -4),
            (12, 12),

            (-5, -5),
            (-5, 13),
            (13, -5),
            (13, 13)
        ];
        let result = potential_move_points(point, player_number, king);
        assert_eq!(result, expected);
    }

    #[test]
    fn potential_jump_points_king_test() {
        let king = true;
        let point = (4, 4);
        let expected = vec![
            (2, 2),
            (2, 6),
            (6, 2),
            (6, 6),

            (1, 1),
            (1, 7),
            (7, 1),
            (7, 7),

            (0, 0),
            (0, 8),
            (8, 0),
            (8, 8),

            (-1, -1),
            (-1, 9),
            (9, -1),
            (9, 9),

            (-2, -2),
            (-2, 10),
            (10, -2),
            (10, 10),

            (-3, -3),
            (-3, 11),
            (11, -3),
            (11, 11),

            (-4, -4),
            (-4, 12),
            (12, -4),
            (12, 12),

            (-5, -5),
            (-5, 13),
            (13, -5),
            (13, 13)
        ];
        let result = potential_jump_points(point, king);
        assert_eq!(result, expected);
    }
}
