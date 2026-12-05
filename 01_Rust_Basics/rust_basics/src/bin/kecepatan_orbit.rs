/*RUMUS FISIKA:

v = sqrt((G * M) / r)

KETERANGAN:
v = Kecepatan orbit (m/s)
G = Konstanta gravitasi universal (6.6743e-11)
M = Massa Matahari (1.989e30 kg)
r = Jarak planet dari Matahari (meter)
*/

fn velocity_orbit(r: f64, m: f64) -> f64 {
    let g = 6.6743e-11;
   (g * m / r).sqrt()
}

fn main() {
    let r = 1.496e11; // Jarak Bumi dari Matahari (meter)
    let m = 1.989e30; // Massa Matahari (kg)
    let v = velocity_orbit(r, m);
    println!("Kecepatan orbit Bumi: {:.2} m/s", v);
}