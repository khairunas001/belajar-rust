use traits_generics::{perkenalkan, ukuran, Penyanyi, Robot};

fn main() {
    let robot = Robot { nama: "R2D2".to_string() };
    perkenalkan(robot);

    fn panggil<T: Penyanyi>(t: T) -> String {
        t.nyanyi()
    }
    println!("{}", panggil(Robot { nama: "B1".to_string() }));

    let (a, b) = ukuran(10, 20);
    println!("{a} dan {b}");
}
