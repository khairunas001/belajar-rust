use async_rust::{hitung_persegi_async, jumlahkan_async};

#[tokio::test]
async fn hitung_persegi_async_berfungsi() {
    assert_eq!(hitung_persegi_async(5).await, 25);
}

#[tokio::test]
async fn test_jumlahkan_async() {
    assert_eq!(jumlahkan_async(vec![1, 2, 3]).await, 14);
}
