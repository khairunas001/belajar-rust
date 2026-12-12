use advanced_patterns::{Angka, ConfigBuilder, Halo, Meter, Render};

fn main() {
    let cfg = ConfigBuilder::new()
        .host("localhost")
        .port(3000)
        .build()
        .expect("config valid");
    println!("config: {cfg:?}");

    let items: Vec<Box<dyn Render>> = vec![Box::new(Halo), Box::new(Angka(42))];
    println!("render: {:?}", advanced_patterns::render_all(&items));

    println!("2.5 m = {} cm", Meter(2.5).to_cm());
}
