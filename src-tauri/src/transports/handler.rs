use axum::{
    Json,
    body::Body,
    extract::State,
    http::{StatusCode, header},
    middleware::Next,
    response::IntoResponse,
};
use futures_util::lock::Mutex;
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager};
use tokio::sync::RwLock;
use webrtc::peer_connection::RTCSessionDescription;

use crate::{
    transports::webrtc::WebRTCInterface,
    utils::models::{MakeOfferReq, MakeOfferRes, SessionId},
};

type HttpRequest = axum::http::Request<Body>;

#[derive(Deserialize, Serialize, Clone)]
pub enum FileType {
    Audio,
    Video,
    Document,
    Image,
}

#[derive(Deserialize)]
pub struct WsSessionQuery {
    pub session: String,
}

pub async fn verify_session_id(
    State(app): State<AppHandle>,
    req: HttpRequest,
    next: Next,
) -> Result<impl IntoResponse, StatusCode> {
    let id = {
        let header = match req.headers().get(header::AUTHORIZATION) {
            Some(h) => h.to_str(),
            None => return Err(StatusCode::UNAUTHORIZED),
        };
        match header {
            Ok(id_str) => match id_str.strip_prefix("Bearer ") {
                Some(stripped_id) => String::from(stripped_id),
                None => return Err(StatusCode::UNAUTHORIZED),
            },
            Err(_) => return Err(StatusCode::UNAUTHORIZED),
        }
    };

    let state = app.state::<Mutex<SessionId>>();
    let state_guard = state.lock().await;
    let sess_guard = state_guard.0;

    let sess_id = sess_guard.to_string();

    let is_authorised = sess_id == id;

    if !is_authorised {
        return Err(StatusCode::UNAUTHORIZED);
    }

    Ok(next.run(req).await)
}

pub async fn make_offer(
    State(app): State<AppHandle>,
    Json(req): Json<MakeOfferReq>,
) -> Result<impl IntoResponse, StatusCode> {
    let offer: RTCSessionDescription =
        serde_json::from_str(&req.offer).map_err(|_| StatusCode::BAD_REQUEST)?;

    let webrtc_state = app.state::<RwLock<Option<WebRTCInterface>>>();
    let write_lock = webrtc_state.write().await;

    match &*write_lock {
        Some(lock) => {
            lock.peer_conn
                .set_remote_description(offer)
                .await
                .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

            let answer = lock
                .peer_conn
                .create_answer(None)
                .await
                .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

            let serialized_ans =
                serde_json::to_string(&answer).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

            lock.peer_conn
                .set_local_description(answer)
                .await
                .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

            Ok(Json::from(MakeOfferRes {
                answer: serialized_ans,
            }))
        }
        None => Err(StatusCode::INTERNAL_SERVER_ERROR),
    }
}
