use shapes::{Shape, Point};

#[test]
fn rectangle_area() {
    let r = Shape::Rectangle { width: 2.0, height: 5.0 };
    assert_eq!(r.area(), 10.0);
}

#[test]
fn point_struct() {
    let p = Point::new(0.0, 0.0);
    assert_eq!(p.jarak_dari_origin(), 0.0);
}
