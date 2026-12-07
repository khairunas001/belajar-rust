use traits_generics::{perkenalkan, Penyanyi, Robot};

struct Kucing;

impl Penyanyi for Kucing {
    fn nyanyi(&self) -> String {
        "meong!".to_string()
    }
}

#[test]
fn impl_trait_multiple_types() {
    perkenalkan(Robot { nama: "R2D2".to_string() });
    perkenalkan(Kucing);
    assert_eq!(Penyanyi::nyanyi(&Kucing), "meong!");
}
