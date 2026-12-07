//! Contoh padanan Java -> Rust.

/// Seperti class `User` sederhana di Java, tapi sebagai struct + impl.
pub struct User {
    pub name: String,
    age: u32,
}

impl User {
    /// "Constructor" ala Rust (fungsi associated, dipanggil `User::new(...)`).
    pub fn new(name: &str, age: u32) -> Self {
        Self {
            name: name.to_string(),
            age,
        }
    }

    /// Method (seperti method instance di Java). `&self` = pinjam read-only.
    pub fn is_adult(&self) -> bool {
        self.age >= 18
    }

    pub fn age(&self) -> u32 {
        self.age
    }
}

/// Java: return null kalau tidak ketemu. Rust: pakai Option.
pub fn find_user<'a>(users: &'a [User], name: &str) -> Option<&'a User> {
    users.iter().find(|u| u.name == name)
}

/// Java: throw exception. Rust: kembalikan Result.
pub fn parse_port(input: &str) -> Result<u16, String> {
    let port: u16 = input
        .parse()
        .map_err(|_| format!("bukan angka port yang valid: {input}"))?;
    if port == 0 {
        return Err("port tidak boleh 0".to_string());
    }
    Ok(port)
}

/// Trait seperti interface di Java.
pub trait Greet {
    fn greet(&self) -> String;
}

impl Greet for User {
    fn greet(&self) -> String {
        format!("Halo, saya {}", self.name)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn user_constructor_and_method() {
        let u = User::new("Budi", 20);
        assert!(u.is_adult());
        assert_eq!(u.age(), 20);
    }

    #[test]
    fn find_user_option() {
        let users = vec![User::new("Ana", 17), User::new("Budi", 20)];
        assert_eq!(find_user(&users, "Ana").unwrap().name, "Ana");
        assert!(find_user(&users, "Zed").is_none());
    }

    #[test]
    fn parse_port_result() {
        assert_eq!(parse_port("8080"), Ok(8080));
        assert!(parse_port("abc").is_err());
        assert!(parse_port("0").is_err());
    }

    #[test]
    fn trait_like_interface() {
        let u = User::new("Ana", 17);
        assert_eq!(u.greet(), "Halo, saya Ana");
    }
}
