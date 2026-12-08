use std::collections::HashMap;
use aochelpers::*;
use num_traits::ops::checked::{CheckedAdd, CheckedSub};

#[test]
fn add_coordinates() {
    let base = Coordinate{x:1, y:1};
    let delta = Coordinate{x:2, y:3};
    let expected = Coordinate{x:3, y:4};
    assert_eq!(base + delta, expected);
}

#[test]
fn sub_coordinates() {
    let base = Coordinate{x:1, y:1};
    let delta = Coordinate{x:2, y:3};
    let expected = Coordinate{x: -1, y:-2};
    assert_eq!(base - delta, expected);
}

#[test]
fn mul_coordinates() {
    let base = Coordinate{x:1, y:2};
    let delta = 3;
    let expected = Coordinate{x: 3, y:6};
    assert_eq!(base * delta, expected);

    let base = Coordinate{x:1, y:2};
    let delta = -3;
    let expected = Coordinate{x: -3, y:-6};
    assert_eq!(base * delta, expected);
}


#[test]
fn checked_add_coordinates() {
    let base: Coordinate<usize> =Coordinate{x: 0,y:0};
    let delta: Coordinate<usize> = Coordinate{x:1,y:0};
    assert_eq!(base.checked_add(&delta), Some(Coordinate{x:1,y:0}));

    let base: Coordinate<usize> =Coordinate{x: usize::MAX,y:0};
    let delta: Coordinate<usize> = Coordinate{x:1,y:0};
    assert_eq!(base.checked_add(&delta), None);

    let base: Coordinate<usize> =Coordinate{x: 0,y:0};
    let delta: Coordinate<usize> = Coordinate{x:0,y:1};
    assert_eq!(base.checked_add(&delta), Some(Coordinate{x:0,y:1}));

    let base: Coordinate<usize> =Coordinate{x: 0, y: usize::MAX};
    let delta: Coordinate<usize> = Coordinate{x:0,y:1};
    assert_eq!(base.checked_add(&delta), None);
}



#[test]
fn checked_sub_coordinates() {
    let base: Coordinate<usize> =Coordinate{x:1,y:1};
    let delta: Coordinate<usize> = Coordinate{x:1,y:0};
    assert_eq!(base.checked_sub(&delta), Some(Coordinate { x: 0, y:1 }));

    let base: Coordinate<usize> =Coordinate{x:1,y:1};
    let delta: Coordinate<usize>  = Coordinate{x:0,y:1};
    assert_eq!(base.checked_sub(&delta), Some(Coordinate{x:1, y:0}));

    let base: Coordinate<usize> =Coordinate{x:0,y:0};
    let delta: Coordinate<usize> = Coordinate{x:1,y:0};
    assert_eq!(base.checked_sub(&delta), None);

    let base: Coordinate<usize> =Coordinate{x:0,y:0};
    let delta: Coordinate<usize>  = Coordinate{x:0,y:1};
    assert_eq!(base.checked_sub(&delta), None);

}

#[test]
fn checked_neighbour() {
    let base: Coordinate<usize> =Coordinate{x:0,y:0};
    assert_eq!(base.checked_neighbour(Direction::NorthWest), None);
    assert_eq!(base.checked_neighbour(Direction::North), None);
    assert_eq!(base.checked_neighbour(Direction::NorthEast), None);
    assert_eq!(base.checked_neighbour(Direction::East), Some(Coordinate{x:1, y:0}));
    assert_eq!(base.checked_neighbour(Direction::SouthEast), Some(Coordinate{x:1, y:1}));
    assert_eq!(base.checked_neighbour(Direction::South), Some(Coordinate{x:0,y:1}));
    assert_eq!(base.checked_neighbour(Direction::SouthWest), None);
    assert_eq!(base.checked_neighbour(Direction::West), None);
    
}


#[test]
fn add_assign_coordinates() {
    let mut base = Coordinate{x:1, y:1};
    let delta  = Coordinate{x:2, y:3};
    base += delta;
    let expected = Coordinate{x:3, y:4};
    assert_eq!(base, expected);
}

#[test]
fn sub_assign_coordinates() {
    let mut base = Coordinate{x:1, y:1};
    let delta  = Coordinate{x:2, y:3};
    base -= delta;
    let expected = Coordinate{x: -1, y:-2};
    assert_eq!(base, expected);
}

#[test]
fn directional_neighbour() {
    assert_eq!(Coordinate{x:0,y:0}.neighbour(Direction::North), Coordinate{x:0, y:-1});
    assert_eq!(Coordinate{x:0,y:0}.neighbour(Direction::South), Coordinate{x:0, y:1});
    assert_eq!(Coordinate{x:0,y:0}.neighbour(Direction::East), Coordinate{x:1, y:0});
    assert_eq!(Coordinate{x:0,y:0}.neighbour(Direction::West), Coordinate{x:-1, y:0});
}

#[test]
fn neighbours_2d() {
    assert_eq!( 
        Coordinate {x:1, y:1}.neighbours().collect::<Vec<_>>(), 
        vec![Coordinate{x:0, y:1},
             Coordinate{x:2, y:1},
             Coordinate{x:1, y:0},
             Coordinate{x:1, y:2}]);
}


#[test]
fn extended_neighbours_2d() {
    assert_eq!( 
        Coordinate {x:1, y:1}.extended_neighbours().collect::<Vec<_>>(), 
        vec![Coordinate{x:0, y:0},
             Coordinate{x:0, y:1},
             Coordinate{x:0, y:2},
             Coordinate{x:1, y:0},
             Coordinate{x:1, y:2},
             Coordinate{x:2, y:0},
             Coordinate{x:2, y:1},
             Coordinate{x:2, y:2}]);
}

#[test]
fn hex_neighbours_2d() {
    assert_eq!( 
        Coordinate{x:1, y:1}.hex_neighbours().collect::<Vec<_>>(), 
        vec![Coordinate{x:-1, y:1},
             Coordinate{x:3, y:1},
             Coordinate{x:2, y:0},
             Coordinate{x:2, y:2},
             Coordinate{x:0, y:0},
             Coordinate{x:0, y:2}]);
}

#[test]
fn triangle_neighbours_2d() {
    assert_eq!(Coordinate { x: 1, y:1}.triangle_neighbours().collect::<Vec<_>>(), vec![ Coordinate { x: 0, y:1 }, Coordinate { x: 2, y: 1}, Coordinate { x: 1, y: 0} ]);
    assert_eq!(Coordinate { x: 2, y:1}.triangle_neighbours().collect::<Vec<_>>(), vec![  Coordinate { x: 1, y:1}, Coordinate { x: 3, y:1 }, Coordinate { x: 2, y: 2} ]);

}


#[test]
fn mul_coordinates3d() {
    let base = Coordinate3d{x:1, y:2, z:3};
    let delta = 3;
    let expected = Coordinate3d{x: 3, y:6, z:9};
    assert_eq!(base * delta, expected);

    let base = Coordinate3d{x:1, y:2, z:3};
    let delta = -3;
    let expected = Coordinate3d{x: -3, y:-6, z:-9};
    assert_eq!(base * delta, expected);
}

#[test]
fn neighbours_3d() {
    assert_eq!( 
        Coordinate3d{x:1, y:1, z:1}.neighbours(), 
        vec![Coordinate3d{x:0, y:1, z:1},
             Coordinate3d{x:2, y:1, z:1},
             Coordinate3d{x:1, y:0, z:1},
             Coordinate3d{x:1, y:2, z:1},
             Coordinate3d{x:1, y:1, z:0},
             Coordinate3d{x:1, y:1, z:2}]);
}

#[test]
fn extended_neighbours_3d() {
    assert_eq!( 
        Coordinate3d{x:1, y:1, z:1}.extended_neighbours(), 
        vec![Coordinate3d{x: 0, y: 0, z:0},
             Coordinate3d{x: 0, y: 1, z:0},
             Coordinate3d{x: 0, y: 2, z:0},
             Coordinate3d{x: 1, y: 0, z:0},
             Coordinate3d{x: 1, y: 1, z:0},
             Coordinate3d{x: 1, y: 2, z:0},
             Coordinate3d{x: 2, y: 0, z:0},
             Coordinate3d{x: 2, y: 1, z:0},
             Coordinate3d{x: 2, y: 2, z:0},
             
             Coordinate3d{x: 0, y: 0, z:1},
             Coordinate3d{x: 0, y: 1, z:1},
             Coordinate3d{x: 0, y: 2, z:1},
             Coordinate3d{x: 1, y: 0, z:1},
             Coordinate3d{x: 1, y: 2, z:1},
             Coordinate3d{x: 2, y: 0, z:1},
             Coordinate3d{x: 2, y: 1, z:1},
             Coordinate3d{x: 2, y: 2, z:1},
             
             Coordinate3d{x: 0, y: 0, z:2},
             Coordinate3d{x: 0, y: 1, z:2},
             Coordinate3d{x: 0, y: 2, z:2},
             Coordinate3d{x: 1, y: 0, z:2},
             Coordinate3d{x: 1, y: 1, z:2},
             Coordinate3d{x: 1, y: 2, z:2},
             Coordinate3d{x: 2, y: 0, z:2},
             Coordinate3d{x: 2, y: 1, z:2},
             Coordinate3d{x: 2, y: 2, z:2},]);
}

#[test]
fn scored_item_ordering() {
    /* 
    Reminder: std::collections::BinaryHeap is a max-heap, so score comparisons are backward.
    Smallest cost wins.
    (y,x) used as tie-breaker in this case as the payload is a Coordinate
    */
    let first = ScoredItem{ cost: 3, item: Coordinate{x:1, y:1}};
    let second = ScoredItem{ cost: 1, item: Coordinate{x:3, y:6}};
    let third = ScoredItem{ cost: 1, item: Coordinate{x:1, y:1}};
    assert!(first < second);
    assert!(first < third);
    assert!(second < third);
}

#[test]
fn manhattan_distance() {
    assert_eq!(Coordinate{x:0,  y:0 }.manhattan_distance(&Coordinate{x:0,  y:0}), 0);
    assert_eq!(Coordinate{x:0,  y:0 }.manhattan_distance(&Coordinate{x:1,  y:1}), 2);
    assert_eq!(Coordinate{x:1,  y:1 }.manhattan_distance(&Coordinate{x:0,  y:0}), 2);
    assert_eq!(Coordinate{x:0,  y:0 }.manhattan_distance(&Coordinate{x:-1, y:0}), 1);
    assert_eq!(Coordinate{x:-1, y:0 }.manhattan_distance(&Coordinate{x:0,  y:0}), 1);
    assert_eq!(Coordinate{x:-1, y:-1}.manhattan_distance(&Coordinate{x:0,  y:0}), 2);
}

#[test]
fn manhattan_distance_3d() {
    assert_eq!(Coordinate3d{x:0,  y:0,  z:0}.manhattan_distance(&Coordinate3d{x:0,  y:0, z:0 }), 0);
    assert_eq!(Coordinate3d{x:0,  y:0,  z:0}.manhattan_distance(&Coordinate3d{x:1,  y:1, z:0 }), 2);
    assert_eq!(Coordinate3d{x:1,  y:1,  z:0}.manhattan_distance(&Coordinate3d{x:0,  y:0, z:0 }), 2);
    assert_eq!(Coordinate3d{x:0,  y:0,  z:0}.manhattan_distance(&Coordinate3d{x:-1, y:0, z:0 }), 1);
    assert_eq!(Coordinate3d{x:-1, y:0,  z:0}.manhattan_distance(&Coordinate3d{x:0,  y:0, z:0 }), 1);
    assert_eq!(Coordinate3d{x:-1, y:-1, z:0}.manhattan_distance(&Coordinate3d{x:0,  y:0, z:0 }), 2);
    assert_eq!(Coordinate3d{x:1,  y:1,  z:1}.manhattan_distance(&Coordinate3d{x:0,  y:0, z:0 }), 3);
    assert_eq!(Coordinate3d{x:0,  y:0,  z:0}.manhattan_distance(&Coordinate3d{x:0,  y:0, z:1 }), 1);
    assert_eq!(Coordinate3d{x:0,  y:0,  z:0}.manhattan_distance(&Coordinate3d{x:0,  y:0, z:-1}), 1);
    assert_eq!(Coordinate3d{x:0,  y:0,  z:0}.manhattan_distance(&Coordinate3d{x:1,  y:0, z:-1}), 2);
}

#[test]
fn area_2d(){
    let c1 = Coordinate{x:1, y:1};
    let c2 = Coordinate{x:0, y:0};
    let c3 = Coordinate{x:1, y:0};
    let c4 = Coordinate{x:0, y:1};
    assert_eq!(Rectangle::new(c1, c2).area(), 1);
    assert_eq!(Rectangle::new(c2, c1).area(), 1);
    assert_eq!(Rectangle::new(c3, c4).area(), 1);
    assert_eq!(Rectangle::new(c4, c3).area(), 1);
    assert_eq!(Rectangle::new(c1, c3).area(), 0);
    assert_eq!(Rectangle::new(c2, c4).area(), 0);
}

#[test]
fn contains_points(){
    let r1 = Rectangle{
        top_left: Coordinate{x:0, y:0},
        bottom_right: Coordinate{x:2,y:2}
    };
    for x in -1..=3 {
        for y in -1..=3 {
            if (0..=2).contains(&x) && (0..=2).contains(&y) {
                assert!(r1.contains(&Coordinate { x, y}))
            } else {
                assert!(! r1.contains(&Coordinate { x, y}))
            }
        }

    }
}

#[test]
fn intersection_2d_diagonal_offset() {
    let r1 = Rectangle{
        top_left: Coordinate{x:0, y:0},
        bottom_right: Coordinate{x:2,y:2}
    };
    let r2 = Rectangle{
        top_left: Coordinate{x:1, y:1},
        bottom_right: Coordinate{x:3,y:3}
    };
    let expected = Rectangle{
            top_left: Coordinate{x:1, y:1}, 
            bottom_right: Coordinate{x:2, y:2}};
    assert_eq!(r1.intersection(&r2), Some(expected));
    assert_eq!(r2.intersection(&r1), Some(expected));

    let r3 = Rectangle{top_left: Coordinate { x: -1, y:1}, bottom_right: Coordinate { x: 1, y:3}};
    let expected = Rectangle{top_left: Coordinate{x:0, y:1}, bottom_right: Coordinate{x:1, y:2}};
    assert_eq!(r1.intersection(&r3), Some(expected));
    assert_eq!(r3.intersection(&r1), Some(expected));

}

#[test]
fn intersection_2d_y_offset() {
    let r1 = Rectangle{
        top_left: Coordinate{x:0, y:0},
        bottom_right: Coordinate{x:2,y:2}
    };
    let r2 = Rectangle{
        top_left: Coordinate{x:0, y:1},
        bottom_right: Coordinate{x:2,y:3}
    };
    let expected = Rectangle{
            top_left: Coordinate{x:0, y:1}, 
            bottom_right: Coordinate{x:2, y:2}};
    assert_eq!(r1.intersection(&r2), Some(expected));
    assert_eq!(r2.intersection(&r1), Some(expected));

}

#[test]
fn intersection_2d_x_offset() {
    let r1 = Rectangle{
        top_left: Coordinate{x:0, y:0},
        bottom_right: Coordinate{x:2,y:2}
    };
    let r2 = Rectangle{
        top_left: Coordinate{x:1, y:0},
        bottom_right: Coordinate{x:3,y:2}
    };
    let expected = Rectangle{
            top_left: Coordinate{x:1, y:0}, 
            bottom_right: Coordinate{x:2, y:2}};
    assert_eq!(r1.intersection(&r2), Some(expected));
    assert_eq!(r2.intersection(&r1), Some(expected));

    
}

#[test]
fn intersection_2d_non_overlap() {
    let r1 = Rectangle{
        top_left: Coordinate{x:0, y:0},
        bottom_right: Coordinate{x:1,y:1}
    };
    let r2 = Rectangle{
        top_left: Coordinate{x:2, y:2},
        bottom_right: Coordinate{x:3,y:3}
    };
    assert_eq!(r1.intersection(&r2), None);
    assert_eq!(r2.intersection(&r1), None);
}
#[test]
fn intersection_entirely_bounded() {
    let r1 = Rectangle{
        top_left: Coordinate{x:0, y:0},
        bottom_right: Coordinate{x:3,y:3}
    };
    let r2 = Rectangle{
        top_left: Coordinate{x:1, y:1},
        bottom_right: Coordinate{x:2,y:2}
    };
    let expected = Rectangle{
        top_left: Coordinate{x:1, y:1}, 
        bottom_right: Coordinate{x:2, y:2}};

    assert_eq!(r1.intersection(&r2), Some(expected));
    assert_eq!(r2.intersection(&r1), Some(expected));
}

#[test]
fn single_number_grid() {
    assert_eq!(parse_number_grid::<isize, i32>("1"), HashMap::from([(Coordinate{x:0, y:0}, 1_i32)]))
}

#[test]
fn empty_number_grid() {
    assert_eq!(parse_number_grid::<i32, i32>(""), HashMap::new())
}

#[test]
fn number_grid_row() {
    assert_eq!(parse_number_grid::<i32, i32>("12"), HashMap::from([(Coordinate{x:0, y:0}, 1_i32), (Coordinate{x:1, y:0}, 2_i32)]))
}


#[test]
fn number_grid_col() {
    assert_eq!(parse_number_grid::<i32, i32>("1\n2"), HashMap::from([(Coordinate{x:0, y:0}, 1_i32), (Coordinate{x:0, y:1}, 2_i32)]))
}

#[test]
fn construct_label_empty() {
    let res = "".parse::<Label>();
    assert!(res.is_ok());
    let expected =  Label::from(0_usize);
    let value = res.unwrap();
    assert_eq!(&value, &expected);
    assert_eq!(value.to_string(), "".to_string());
}

#[test]
fn construct_label_number() {
    let res = "12".parse::<Label>();
    assert!(res.is_ok());
    let expected =  Label::from(38);
    let value = res.unwrap();
    assert_eq!(&value, &expected);
    assert_eq!(value.to_string(), "12".to_string());
}

#[test]
fn construct_label_letter() {
    let res = "a".parse::<Label>();
    assert!(res.is_ok());
    let expected =  Label::from(10);
    let value = res.unwrap();
    assert_eq!(&value, &expected);
    assert_eq!(value.to_string(), "a".to_string());}

#[test]
fn construct_label_letters() {
    let res = "az".parse::<Label>();
    assert!(res.is_ok());
    let value: Label = res.unwrap();

    let expected =  Label::from(395);
    assert_eq!(&value, &expected);
    assert_eq!(value.to_string(), "az".to_string());}

#[test]
fn construct_label_caps() {
    let res = "AZ".parse::<Label>();
    assert!(res.is_ok());
    let value: Label = res.unwrap();

    let expected =  Label::from(395);
    assert_eq!(&value, &expected);
    assert_eq!(value.to_string(), "az".to_string());
}
#[test]
fn construct_label_invalid() {
    let res = "hello!".parse::<Label>();
    assert!(res.is_err());
}


#[test]
fn test_label_ends() {
    let res = "AZ".parse::<Label>();
    assert!(res.is_ok());
    let value: Label = res.unwrap();
    assert!(value.ends_with('z'));
    assert!(!value.ends_with('a'))
}

// matrix_to_echelon_form: each row is an augmented row [coefficients..., constant].

#[test]
fn echelon_already_reduced() {
    let m = vec![vec![1, 0, 3], vec![0, 1, 4]];
    assert_eq!(matrix_to_echelon_form(m), vec![vec![1, 0, 3], vec![0, 1, 4]]);
}

#[test]
fn echelon_two_by_two() {
    // x + y = 3, x - y = 1  =>  x = 2, y = 1
    let m = vec![vec![1, 1, 3], vec![1, -1, 1]];
    assert_eq!(matrix_to_echelon_form(m), vec![vec![1, 0, 2], vec![0, 1, 1]]);
}

#[test]
fn echelon_rows_out_of_order() {
    let m = vec![vec![0, 1, 2], vec![1, 0, 3]];
    assert_eq!(matrix_to_echelon_form(m), vec![vec![1, 0, 3], vec![0, 1, 2]]);
}

#[test]
fn echelon_three_by_three() {
    // x + y + z = 6, 2y + 5z = -4, 2x + 5y - z = 27  =>  (5, 3, -2)
    let m = vec![vec![1, 1, 1, 6], vec![0, 2, 5, -4], vec![2, 5, -1, 27]];
    assert_eq!(
        matrix_to_echelon_form(m),
        vec![vec![1, 0, 0, 5], vec![0, 1, 0, 3], vec![0, 0, 1, -2]]
    );
}

#[test]
fn echelon_non_unit_pivots() {
    // 2x + 3y = 8, 3x + 2y = 7  =>  x = 1, y = 2 (exercises the row-scaling path)
    let m = vec![vec![2, 3, 8], vec![3, 2, 7]];
    assert_eq!(matrix_to_echelon_form(m), vec![vec![1, 0, 1], vec![0, 1, 2]]);
}

#[test]
fn echelon_divides_out_common_factor_and_pads() {
    let m = vec![vec![2, 4, 6]];
    assert_eq!(matrix_to_echelon_form(m), vec![vec![1, 2, 3], vec![0, 0, 0]]);
}

#[test]
fn echelon_coprime_pivots_do_not_overflow_i32() {
    // Pairwise-coprime leading coefficients force row scaling at every pivot.
    // Multiplying by the whole pivot value used to overflow i32 here; the
    // result must match the same reduction done in i128.
    let rows: Vec<Vec<i64>> = vec![
        vec![7, 11, 13, 17, 19, 23, 101],
        vec![29, 31, 37, 41, 43, 47, 211],
        vec![53, 59, 61, 67, 71, 73, 307],
        vec![79, 83, 89, 97, 101, 103, 401],
        vec![107, 109, 113, 127, 131, 137, 503],
        vec![139, 149, 151, 157, 163, 167, 601],
    ];
    let small: Vec<Vec<i32>> = rows.iter().map(|r| r.iter().map(|&v| v as i32).collect()).collect();
    let big: Vec<Vec<i128>> = rows.iter().map(|r| r.iter().map(|&v| v as i128).collect()).collect();
    let expected: Vec<Vec<i32>> = matrix_to_echelon_form(big)
        .iter()
        .map(|r| r.iter().map(|&v| i32::try_from(v).unwrap()).collect())
        .collect();
    assert_eq!(matrix_to_echelon_form(small), expected);
}

#[test]
fn echelon_dependent_rows() {
    // second row is 2x the first: one free variable, padded with a zero row
    let m = vec![vec![1, 1, 2], vec![2, 2, 4]];
    assert_eq!(matrix_to_echelon_form(m), vec![vec![1, 1, 2], vec![0, 0, 0]]);
}

#[test]
fn echelon_negative_leading_entry() {
    let m = vec![vec![-2, -4, -6], vec![0, 3, 3]];
    assert_eq!(matrix_to_echelon_form(m), vec![vec![1, 0, 1], vec![0, 1, 1]]);
}

#[test]
fn echelon_zero_in_solution() {
    // x + y = 1, x - y = 1  =>  x = 1, y = 0
    let m = vec![vec![1, 1, 1], vec![1, -1, 1]];
    assert_eq!(matrix_to_echelon_form(m), vec![vec![1, 0, 1], vec![0, 1, 0]]);
}

#[test]
fn echelon_i64() {
    let m = vec![vec![1i64, 1, 3], vec![1, -1, 1]];
    assert_eq!(matrix_to_echelon_form(m), vec![vec![1i64, 0, 2], vec![0, 1, 1]]);
}

#[test]
fn echelon_all_zero() {
    let m = vec![vec![0, 0, 0]];
    assert_eq!(matrix_to_echelon_form(m), vec![vec![0, 0, 0], vec![0, 0, 0]]);
}

#[test]
fn echelon_empty() {
    let m: Vec<Vec<i32>> = vec![];
    assert_eq!(matrix_to_echelon_form(m), Vec::<Vec<i32>>::new());
}

// matrix_to_echelon_form_multiple_constants: rows are [coefficients..., x_const, y_const].

#[test]
fn echelon_two_constants_simple() {
    // x + y = (3, 5), x - y = (1, 1)  =>  x = (2, 3), y = (1, 2)
    let m = vec![vec![1, 1, 3, 5], vec![1, -1, 1, 1]];
    assert_eq!(
        matrix_to_echelon_form_multiple_constants(m, 2),
        vec![vec![1, 0, 2, 3], vec![0, 1, 1, 2]]
    );
}

#[test]
fn echelon_two_constants_non_unit_pivots() {
    // 2a + 3b = (8, 13), 3a + 2b = (7, 12)  =>  a = (1, 2), b = (2, 3)
    // exercises scale_row_for_pivot with both constant columns
    let m = vec![vec![2, 3, 8, 13], vec![3, 2, 7, 12]];
    assert_eq!(
        matrix_to_echelon_form_multiple_constants(m, 2),
        vec![vec![1, 0, 1, 2], vec![0, 1, 2, 3]]
    );
}

#[test]
fn echelon_two_constants_matches_single_constant_runs() {
    // Solving x and y together must give the same answers as solving each separately.
    let coeffs: Vec<Vec<i64>> = vec![vec![2, 3], vec![3, 2]];
    let xs = [8, 7];
    let ys = [13, 12];
    let with = |c: &[i64]| -> Vec<Vec<i64>> {
        coeffs.iter().zip(c).map(|(r, &k)| [r.clone(), vec![k]].concat()).collect()
    };
    let x_only = matrix_to_echelon_form(with(&xs));
    let y_only = matrix_to_echelon_form(with(&ys));
    let both = matrix_to_echelon_form_multiple_constants(
        coeffs
            .iter()
            .zip(xs.iter().zip(ys))
            .map(|(r, (&x, y))| [r.clone(), vec![x, y]].concat())
            .collect(),
        2,
    );
    for i in 0..coeffs.len() {
        assert_eq!(both[i][2] / both[i][i], x_only[i][2] / x_only[i][i]);
        assert_eq!(both[i][3] / both[i][i], y_only[i][2] / y_only[i][i]);
    }
}

#[test]
fn echelon_two_constants_rows_out_of_order() {
    let m = vec![vec![0, 1, 2, 7], vec![1, 0, 3, 9]];
    assert_eq!(
        matrix_to_echelon_form_multiple_constants(m, 2),
        vec![vec![1, 0, 3, 9], vec![0, 1, 2, 7]]
    );
}

#[test]
fn echelon_two_constants_midpoint_chain() {
    // 2026 day 7 "requires simultaneous equation" shape: P is between A and X,
    // X is between P and B, with A = (0,0) folded in and B = (6,6).
    // Variables [P, X, B]  =>  P = (2,2), X = (4,4), B = (6,6)
    let m = vec![
        vec![2, -1, 0, 0, 0],
        vec![-1, 2, -1, 0, 0],
        vec![0, 0, 1, 6, 6],
    ];
    assert_eq!(
        matrix_to_echelon_form_multiple_constants(m, 2),
        vec![
            vec![1, 0, 0, 2, 2],
            vec![0, 1, 0, 4, 4],
            vec![0, 0, 1, 6, 6],
        ]
    );
}

#[test]
fn echelon_two_constants_leading_entry_not_one() {
    // 3a = (4, 5): no integer solution, so the leading 3 must be kept rather than divided out
    let m = vec![vec![3, 0, 4, 5]];
    assert_eq!(
        matrix_to_echelon_form_multiple_constants(m, 2),
        vec![vec![3, 0, 4, 5], vec![0, 0, 0, 0]]
    );
}

#[test]
fn echelon_two_constants_dependent_rows() {
    let m = vec![vec![1, 1, 2, 4], vec![2, 2, 4, 8]];
    assert_eq!(
        matrix_to_echelon_form_multiple_constants(m, 2),
        vec![vec![1, 1, 2, 4], vec![0, 0, 0, 0]]
    );
}
