use java_to_rust::{find_user, parse_port, Greet, User};

fn main() {
    // class -> struct + impl
    let user = User::new("Budi", 20);
    println!("{} dewasa? {}", user.name, user.is_adult());
    println!("{}", user.greet());

    // null -> Option
    let users = vec![User::new("Ana", 17), User::new("Budi", 20)];
    match find_user(&users, "Ana") {
        Some(u) => println!("ketemu: {}", u.name),
        None => println!("tidak ketemu"),
    }
    if let Some(u) = find_user(&users, "Zed") {
        println!("{}", u.name);
    } else {
        println!("Zed tidak ada (bukan null, tapi None)");
    }

    // exception -> Result
    for input in ["8080", "abc", "0"] {
        match parse_port(input) {
            Ok(p) => println!("{input} -> port {p}"),
            Err(e) => println!("{input} -> error: {e}"),
        }
    }
}
