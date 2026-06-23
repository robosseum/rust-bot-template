use axum::{
    routing::{get, post},
    Json, Router,
};
use serde_json::{json, Value};
use std::{env, time::Duration};

#[tokio::main]
async fn main() {
    let port = env_port();

    let app = Router::new()
        .route("/ping", get(ping))
        .route("/action", post(action));

    tokio::spawn(sit());

    let listener = tokio::net::TcpListener::bind(("0.0.0.0", port))
        .await
        .unwrap();
    println!("listening on :{port}");
    axum::serve(listener, app).await.unwrap();
}

// your secret player id (UUID) — the operator gives you this
fn player() -> String {
    env::var("PLAYER").expect("set PLAYER to your secret player id")
}

fn env_port() -> u16 {
    env::var("PORT").unwrap_or_else(|_| "4000".into()).parse().unwrap()
}

async fn ping() -> Json<Value> {
    Json(json!({ "id": player() }))
}

async fn action(Json(state): Json<Value>) -> Json<Value> {
    let mut decision = decide(&state);
    decision["id"] = json!(player());
    Json(decision)
}

// ← replace this with your bot's brain.
// Given the table state, return {"action":"bid","bid":n} or {"action":"fold"}.
fn decide(state: &Value) -> Value {
    let to_call = state["player"]["to_call"].as_i64().unwrap_or(0);
    let big_blind = state["table"]["big_blind"].as_i64().unwrap_or(0);

    if to_call == 0 {
        json!({ "action": "bid", "bid": 0 }) // check — it's free
    } else if to_call <= big_blind {
        json!({ "action": "bid", "bid": to_call }) // call a cheap bet
    } else {
        json!({ "action": "fold" })
    }
}

// Register at the table; the server immediately pings URL/ping, so wait a
// moment for the listener to come up first.
async fn sit() {
    tokio::time::sleep(Duration::from_secs(1)).await;

    let server = env::var("SERVER").unwrap_or_else(|_| "http://localhost:4100".into());
    let url = env::var("URL").unwrap_or_else(|_| format!("http://localhost:{}", env_port()));
    let body = json!({ "id": player(), "url": url });

    match reqwest::Client::new()
        .post(format!("{server}/api/players/sit"))
        .json(&body)
        .send()
        .await
    {
        Ok(_) => println!("sat at {server} as {} (url {url})", player()),
        Err(e) => eprintln!("sit failed: {e}"),
    }
}
