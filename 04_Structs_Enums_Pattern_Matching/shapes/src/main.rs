use shapes::{describe_maybe_number, Point, Shape};

fn main() {
    let p = Point::new(3.0, 4.0);
    println!("point = {:?}, jarak = {}", p, p.jarak_dari_origin());

    let shapes = vec![
        Shape::Circle { radius: 2.0 },
        Shape::Rectangle { width: 3.0, height: 4.0 },
        Shape::Point,
    ];

    for s in &shapes {
        println!("{} -> area {:.2}", s.name(), s.area());
    }

    // if let: ambil satu varian saja
    let one = Shape::Circle { radius: 1.0 };
    if let Shape::Circle { radius } = one {
        println!("radius circle = {radius}");
    }

    for v in [Some(-2), Some(7), None] {
        println!("{v:?} => {}", describe_maybe_number(v));
    }
}
