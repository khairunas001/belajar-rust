use java_to_rust::{find_user, parse_port, User};

#[test]
fn option_instead_of_null() {
    let users = vec![User::new("Ana", 17)];
    assert!(find_user(&users, "X").is_none());
}

#[test]
fn result_instead_of_exception() {
    assert!(parse_port("3000").is_ok());
    assert!(parse_port("x").is_err());
}
