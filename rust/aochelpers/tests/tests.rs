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
