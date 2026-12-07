use collections::genap_doublen;

fn main() {
    let angka = vec![1, 2, 3, 4, 5, 6];
    println!("genap_doublen: {:?}", genap_doublen(&angka));

    let huruf: Vec<String> = "rust".chars().map(|c| c.to_string()).collect();
    println!("huruf: {huruf:?}");
}
