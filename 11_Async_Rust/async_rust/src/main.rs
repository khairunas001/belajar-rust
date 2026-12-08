use async_rust::{hitung_persegi_async, jumlahkan_async};
use tokio::time::{sleep, Duration};

#[tokio::main]
async fn main() {
    let luas = hitung_persegi_async(6).await;
    println!("luas 6 x 6 = {luas}");

    let total = jumlahkan_async(vec![1, 2, 3, 4]).await;
    println!("jumlah 1..4 kuadrat = {total}");

    // simulasi async non-blocking: tunggu 10ms
    let mulai = std::time::Instant::now();
    sleep(Duration::from_millis(10)).await;
    println!("sleep async selesai dalam {:?}", mulai.elapsed());
}
