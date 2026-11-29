use axum::{
    Json, Router,
    body::Body,
    extract::{Path, State},
    response::{IntoResponse, Response},
    routing,
};
use tera::Context;

use crate::{
    constants::URL,
    parsers::{FromHtml as _, user::User},
    state::AppState,
    templates::TEMPLATES,
};

use super::error::{self, AppError, Error, render_error};

// Helper function to render templates safely
fn safe_render_template<T: serde::Serialize>(
    template_name: &str,
    context: &T,
) -> Result<String, AppError> {
    let ctx = Context::from_serialize(context).map_err(AppError::Template)?;
    TEMPLATES
        .render(template_name, &ctx)
        .map_err(AppError::Template)
}

// Helper function to create HTML responses
fn create_html_response(content: String, status: u16) -> Result<Response<Body>, AppError> {
    Response::builder()
        .status(status)
        .header("Content-Type", "text/html")
        .body(Body::from(content))
        .map_err(|e| AppError::Server(format!("Failed to build response: {}", e)))
}

pub fn get_router(state: AppState) -> Router {
    Router::new()
        .route("/{username}", routing::get(user))
        .route("/json/{username}", routing::get(json_user))
        .with_state(state)
}

async fn user(State(state): State<AppState>, Path(username): Path<String>) -> impl IntoResponse {
    let dom = state.client.get_html(&format!("{URL}/u/{username}"));
    match dom {
        Ok(dom) => {
            let user = match User::from_html(&dom) {
                Ok(u) => u,
                Err(e) => {
                    return render_error(Error::new(
                        500,
                        format!("Failed to parse user page: {}", e),
                        error::ErrorSource::Internal,
                    ));
                }
            };
            match safe_render_template("user.html", &user) {
                Ok(rendered) => match create_html_response(rendered, 200) {
                    Ok(response) => response,
                    Err(app_err) => render_error(Error::from(app_err)),
                },
                Err(app_err) => render_error(Error::from(app_err)),
            }
        }
        Err(err) => error::construct_error(err),
    }
}

async fn json_user(
    State(state): State<AppState>,
    Path(username): Path<String>,
) -> Result<Json<User>, Response<Body>> {
    let dom = state
        .client
        .get_html(&format!("{URL}/u/{username}"))
        .map_err(error::construct_error)?;

    let user = User::from_html(&dom).map_err(|e| {
        error::render_error(error::Error::new(
            500,
            format!("Failed to parse user page: {}", e),
            error::ErrorSource::Internal,
        ))
    })?;
    Ok(Json(user))
}
