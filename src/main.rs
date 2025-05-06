use axum::{
    routing::{get, post},
    response::IntoResponse,
    http::StatusCode,
    Router,
    Json
};
use common::commands::{
    ActuatorCommand,
    LightCommand,
    DriveCommand,
    Vector2d,
    serde::Serde,
};
use serde::Deserialize;
use std::os::unix::net::UnixStream;
use std::io::Write;
use tower_http::services::ServeDir;

#[derive(Debug, Deserialize)]
struct ActuatorRequest {
    desired_state: DesiredActuatorState,
}

#[derive(Debug, Deserialize)]
enum DesiredActuatorState {
    Idle,
    Reverse,
    Forward,
}

#[derive(Debug, Deserialize)]
struct DriveRequest {
    x: f32,
    y: f32,
}

#[derive(Debug, Deserialize)]
struct LightRequest {
    desired_state: DesiredLightState,
}

#[derive(Debug, Deserialize)]
enum DesiredLightState {
    On,
    Off,
    Blink
}

fn get_unix_stream() -> UnixStream {
    // TODO: Move this path to common
    UnixStream::connect("/tmp/controller_cmd_socket").unwrap()
}

#[tokio::main]
async fn main() {

    let api_router = Router::new()
        .route("/test", get(test))
        .route("/actuator", post(set_actuator_state))
        .route("/drive", post(set_drive_state))
        .route("/light", post(set_light_state));
    let app = Router::new()
        .nest("/api", api_router)
        .nest_service("/", ServeDir::new("static"));

    let listener = tokio::net::TcpListener::bind("0.0.0.0:8000").await.unwrap();

    axum::serve(listener, app).await.unwrap();
}

async fn test() -> impl IntoResponse {
    "Hello World"
}

async fn set_actuator_state(Json(req): Json<ActuatorRequest>) -> impl IntoResponse {
    let command = match req.desired_state {
        DesiredActuatorState::Idle => ActuatorCommand::Idle,
        DesiredActuatorState::Reverse => ActuatorCommand::Reverse,
        DesiredActuatorState::Forward => ActuatorCommand::Forward,
    };

    let mut stream = get_unix_stream();

    let _ = stream.write_all(&command.serialize());
    
    StatusCode::OK
}

async fn set_drive_state(Json(req): Json<DriveRequest>) -> impl IntoResponse {
    let command = DriveCommand::SetVector(Vector2d{x: req.x, y: req.y});

    println!("{:?}", command);

    let mut stream = get_unix_stream();

    let _ = stream.write_all(&command.serialize());

    StatusCode::OK
}

async fn set_light_state(Json(req): Json<LightRequest>) -> impl IntoResponse {
    let command = match req.desired_state {
        DesiredLightState::On => LightCommand::On,
        DesiredLightState::Off => LightCommand::Off,
        DesiredLightState::Blink => LightCommand::Blink
    };

    let mut stream = get_unix_stream();

    let _ = stream.write_all(&command.serialize());

    StatusCode::OK
}
