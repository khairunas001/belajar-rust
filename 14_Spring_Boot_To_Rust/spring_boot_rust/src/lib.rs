pub struct Request {
    pub method: String,
    pub path: String,
    pub body: String,
}

pub struct Response {
    pub status: u16,
    pub body: String,
}

pub async fn handle_health(_req: &Request) -> Response {
    Response {
        status: 200,
        body: "OK".to_string(),
    }
}

pub async fn handle_users(_req: &Request) -> Response {
    Response {
        status: 200,
        body: r#"{"users":[]}"#.to_string(),
    }
}

pub async fn handle_create_user(req: &Request) -> Response {
    Response {
        status: 201,
        body: format!("created: {}", req.body),
    }
}

pub async fn route(req: &Request) -> Response {
    if req.path == "/health" {
        handle_health(req).await
    } else if req.path == "/users" && req.method == "GET" {
        handle_users(req).await
    } else if req.path == "/users" && req.method == "POST" {
        handle_create_user(req).await
    } else {
        Response {
            status: 404,
            body: "not found".to_string(),
        }
    }
}
