use axum::{
    extract::{Path, State},
    routing::{get, patch},
    Json, Router,
};
use serde::Deserialize;
use std::sync::Arc;
use rust_decimal::Decimal;

use crate::{
    error::{AppResult},
    models::Product,
    service::{ProductService, UpdateProduct},
};

#[derive(Clone)]
pub struct AppState {
    pub svc: Arc<ProductService>,
}

#[derive(Deserialize)]
pub struct PatchBody {
    #[serde(default)]
    price: Option<Decimal>,
    #[serde(default)]
    stock: Option<u32>,
}

pub fn routes(state: AppState) -> Router {
    Router::new()
        .route("/health", get(health))
        .route("/products/out-of-stock", get(list_oos))
        .route("/products/:sku", get(get_by_sku).patch(update_product))
        .with_state(state)
}

async fn health() -> &'static str {
    "ok"
}

async fn get_by_sku(State(state): State<AppState>, Path(sku): Path<String>) -> AppResult<Json<Product>> {
    let p = state.svc.get(&sku).await?;
    Ok(Json(p))
}

async fn update_product(
    State(state): State<AppState>,
    Path(sku): Path<String>,
    Json(body): Json<PatchBody>,
) -> AppResult<Json<Product>> {
    let upd = UpdateProduct { price: body.price, stock: body.stock };
    let p = state.svc.update(&sku, upd).await?;
    Ok(Json(p))
}

async fn list_oos(State(state): State<AppState>) -> Json<Vec<Product>> {
    Json(state.svc.list_oos().await)
}
