use std::{net::SocketAddr, time::Duration};

use axum::{
    Router,
    http::{Method, header::AUTHORIZATION},
    middleware,
    routing::post,
};
use axum_server::Handle;
use futures_util::lock::Mutex;
use std::net::TcpListener;
use tauri::{AppHandle, Manager};
use tower_http::cors::CorsLayer;

use crate::transports::handler::{make_offer, verify_session_id};

const PORTS: [&str; 5] = ["5055", "5000", "2130", "1254", "3030"];

fn get_available_listener() -> Result<(TcpListener, String), String> {
    for port in PORTS {
        println!("Testing port {}", port);
        if let Ok(tcp) = TcpListener::bind("0.0.0.0:".to_owned() + port) {
            return Ok((tcp, String::from(port)));
        }
    }

    //Use default with unwrap if tcp was never returned from ports
    let listener =
        TcpListener::bind("0.0.0.0:3000").map_err(|_| "Failed to bind port".to_string())?;

    Ok((listener, String::from("3000")))
}

pub async fn create_server(app_handle: AppHandle) -> Result<String, String> {
    let (listener, port) = get_available_listener()?;
    let handle = Handle::new();
    let app_handle_clone = app_handle.clone();

    let handle_clone = handle.clone();

    tauri::async_runtime::spawn(async move {
        let cors = CorsLayer::new()
            .allow_methods([Method::POST])
            .allow_headers([AUTHORIZATION]);

        let app = Router::new()
            .route("/offer", post(make_offer))
            .route_layer(middleware::from_fn_with_state(
                app_handle_clone.clone(),
                verify_session_id,
            ))
            .layer(cors)
            .with_state(app_handle_clone);

        if let Ok(server) = axum_server::from_tcp(listener) {
            let _ = server
                .handle(handle_clone)
                .serve(app.into_make_service())
                .await;
        }
    });

    let handle_clone = handle.clone();

    let check = async || {
        while let None = handle_clone.listening().await {
            tokio::time::sleep(Duration::from_millis(300)).await;
        }
    };

    let state = app_handle.state::<Mutex<Option<Handle<SocketAddr>>>>();

    tokio::select! {
        _ = check() => {
            {
                let mut val = state.lock().await;
                *val = Some(handle);
            }
            Ok(port)
        },
        _ = tokio::time::sleep(Duration::from_secs(45)) => {
            Err("Failed to start server within time constraint".to_string())
        }
    }
}
