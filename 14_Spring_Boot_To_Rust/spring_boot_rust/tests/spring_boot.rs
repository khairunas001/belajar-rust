use spring_boot_rust::{route, Request};

#[tokio::test]
async fn route_health() {
    let res = route(&Request { method: "GET".into(), path: "/health".into(), body: "".into() }).await;
    assert_eq!(res.status, 200);
}

#[tokio::test]
async fn route_unknown() {
    let res = route(&Request { method: "GET".into(), path: "/x".into(), body: "".into() }).await;
    assert_eq!(res.status, 404);
}
