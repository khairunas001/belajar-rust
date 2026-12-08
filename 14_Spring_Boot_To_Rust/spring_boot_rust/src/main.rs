use spring_boot_rust::{route, Request, Response};

#[tokio::main]
async fn main() {
    for (method, path, body) in [
        ("GET", "/health", ""),
        ("GET", "/users", ""),
        ("POST", "/users", r#"{"name":"Budi"}"#),
        ("GET", "/unknown", ""),
    ] {
        let req = Request {
            method: method.to_string(),
            path: path.to_string(),
            body: body.to_string(),
        };
        let res: Response = route(&req).await;
        println!("{method} {path} -> {} {}", res.status, res.body);
    }
}
