/// Kontrak seperti interface di Java.
pub trait Penyanyi {
    fn nyanyi(&self) -> String;
}

/// Tipe konkret yang mengimplementasikan trait.
pub struct Robot {
    pub nama: String,
}

impl Penyanyi for Robot {
    fn nyanyi(&self) -> String {
        format!("{} berderit-berderit!", self.nama)
    }
}

/// Generic function dengan trait bound: hanya menerima tipe yang bisa `nyanyi()`.
pub fn perkenalkan<T: Penyanyi>(musuh: T) {
    println!("{}", musuh.nyanyi());
}

/// Generic dengan dua tipe sekaligus.
pub fn ukuran<T, U>(a: T, b: U) -> (T, U) {
    (a, b)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn robot_bisa_dengar() {
        let r = Robot { nama: "R2D2".to_string() };
        assert_eq!(r.nyanyi(), "R2D2 berderit-berderit!");
    }

    #[test]
    fn generic_dengan_trait_bound() {
        let r = Robot { nama: "C3PO".to_string() };
        let luar = Penyanyi::nyanyi(&r);
        assert_eq!(luar, "C3PO berderit-berderit!");
        perkenalkan(r);
    }

    #[test]
    fn multiple_generic() {
        let (x, y) = ukuran(1, "dua");
        assert_eq!((x, y), (1, "dua"));
    }
}
