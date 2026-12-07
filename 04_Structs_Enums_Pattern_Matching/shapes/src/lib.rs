//! Contoh struct, enum, dan pattern matching.

#[derive(Debug, Clone, PartialEq)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

impl Point {
    pub fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }

    pub fn jarak_dari_origin(&self) -> f64 {
        (self.x * self.x + self.y * self.y).sqrt()
    }
}

/// Enum: setiap varian bisa membawa data berbeda.
#[derive(Debug, Clone, PartialEq)]
pub enum Shape {
    Circle { radius: f64 },
    Rectangle { width: f64, height: f64 },
    Point,
}

impl Shape {
    pub fn area(&self) -> f64 {
        match self {
            Shape::Circle { radius } => std::f64::consts::PI * radius * radius,
            Shape::Rectangle { width, height } => width * height,
            Shape::Point => 0.0,
        }
    }

    pub fn name(&self) -> &'static str {
        match self {
            Shape::Circle { .. } => "circle",
            Shape::Rectangle { .. } => "rectangle",
            Shape::Point => "point",
        }
    }
}

/// Contoh `if let` dan `match` pada Option.
pub fn describe_maybe_number(v: Option<i32>) -> String {
    match v {
        Some(n) if n < 0 => format!("negatif: {n}"),
        Some(n) => format!("non-negatif: {n}"),
        None => "kosong".to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn point_distance() {
        let p = Point::new(3.0, 4.0);
        assert!((p.jarak_dari_origin() - 5.0).abs() < 1e-9);
    }

    #[test]
    fn shape_area_match() {
        let c = Shape::Circle { radius: 2.0 };
        let r = Shape::Rectangle { width: 3.0, height: 4.0 };
        assert!((c.area() - std::f64::consts::PI * 4.0).abs() < 1e-9);
        assert_eq!(r.area(), 12.0);
        assert_eq!(Shape::Point.area(), 0.0);
    }

    #[test]
    fn describe_option() {
        assert_eq!(describe_maybe_number(Some(-1)), "negatif: -1");
        assert_eq!(describe_maybe_number(Some(5)), "non-negatif: 5");
        assert_eq!(describe_maybe_number(None), "kosong");
    }
}
