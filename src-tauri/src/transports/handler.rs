use std::{
    path::{PathBuf},
};

use axum::{
    body::Body,
    extract::{Query, State},
    http::{header, StatusCode},
    middleware::Next,
    response::IntoResponse,
};
use futures_util::{lock::Mutex};
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager};
use uuid::Uuid;

use crate::utils::helpers::SessionId;


type HttpRequest = axum::http::Request<Body>;

#[derive(Deserialize)]
pub struct UploadPath {
    pub path: PathBuf,
    pub file_type: FileType,
}

#[derive(Deserialize)]
pub struct FileId {
    pub id: Uuid,
}

#[derive(Serialize)]
pub struct DownloadErrResponse {
    pub message: String,
}

#[derive(Clone, Deserialize, Serialize, Copy)]
pub enum FileType {
    Audio,
    Video,
    Document,
    Image,
}

#[derive(Deserialize)]
pub struct UploadFileQuery {
    pub name: String,
    pub size: u64,
    pub file_type: FileType,
}

#[derive(Deserialize)]
pub struct AllowedFileQuery {
    pub file_id: Uuid,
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
    let id = if req.uri().path() == "/ws" {
        let Query(ws_query) = Query::<WsSessionQuery>::try_from_uri(req.uri())
            .map_err(|_| StatusCode::UNAUTHORIZED)?;
        ws_query.session
    } else {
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