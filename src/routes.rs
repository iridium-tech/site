use crate::{
    articles::Article,
    templates::{self, PageMetadata},
};
use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::{Html, IntoResponse, Response},
};
use std::sync::Arc;

#[derive(Clone)]
pub struct AppState {
    pub article: Article,
}

pub async fn home() -> Html<String> {
    templates::page(
        PageMetadata {
            page_title: None,
            description: "A server-rendered proof of concept.",
        },
        templates::home(),
    )
}

pub async fn work() -> Html<String> {
    templates::page(
        PageMetadata {
            page_title: Some("Work"),
            description: "Selected products, developer tools, and automation by and-rs.",
        },
        templates::work(),
    )
}

pub async fn articles(State(state): State<Arc<AppState>>) -> Html<String> {
    templates::page(
        PageMetadata {
            page_title: Some("Articles"),
            description: "Markdown rendered by Rust.",
        },
        templates::articles(&state.article),
    )
}

pub async fn article_page(
    Path(slug): Path<String>,
    State(state): State<Arc<AppState>>,
) -> Response {
    if slug != state.article.slug {
        return not_found().await;
    }

    templates::page(
        PageMetadata {
            page_title: Some(&state.article.title),
            description: &state.article.description,
        },
        templates::article(&state.article),
    )
    .into_response()
}

pub async fn not_found() -> Response {
    (
        StatusCode::NOT_FOUND,
        templates::page(
            PageMetadata {
                page_title: Some("Not found"),
                description: "The requested page does not exist.",
            },
            templates::not_found(),
        ),
    )
        .into_response()
}
