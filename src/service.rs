use crate::{error::{AppError, AppResult}, models::Product, repo::Repository};
use rust_decimal::Decimal;
use rust_decimal::dec;

#[derive(Debug, Clone, Default)]
pub struct UpdateProduct {
    pub price: Option<Decimal>,
    pub stock: Option<u32>,
}

#[derive(Clone)]
pub struct ProductService {
    repo: Repository,
}

impl ProductService {
    pub fn new(repo: Repository) -> Self {
        Self { repo }
    }

    pub async fn get(&self, sku: &str) -> AppResult<Product> {
        self.repo.get(sku).await
    }

    pub async fn list_oos(&self) -> Vec<Product> {
        self.repo.list_out_of_stock().await
    }

    pub async fn update(&self, sku: &str, upd: UpdateProduct) -> AppResult<Product> {
        if upd.price.is_none() && upd.stock.is_none() {
            return Err(AppError::BadRequest("Nothing to update".into()));
        }
        if let Some(price) = upd.price {
            if price < dec!(0.0) {
                return Err(AppError::BadRequest("price must be >= 0".into()));
            }
        }
        if let Some(stock) = upd.stock {
            // allow zero
            if stock > u32::MAX {
                // unreachable but illustrative
                return Err(AppError::BadRequest("stock too large".into()));
            }
        }
        self.repo
            .update(sku, |p| {
                if let Some(price) = upd.price { p.price = price; }
                if let Some(stock) = upd.stock { p.stock = stock; }
            })
            .await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::repo::Repository;
    use serde_json::json;
    use std::io::Write;
    use tempfile::NamedTempFile;
    use tokio::runtime::Runtime;
    use rust_decimal::dec;

    fn svc_with(json: serde_json::Value) -> (Runtime, ProductService, NamedTempFile) {
        let rt = Runtime::new().unwrap();
        let mut tf = NamedTempFile::new().unwrap();
        write!(tf, "{}", serde_json::to_string(&json).unwrap()).unwrap();
        let repo = rt.block_on(async { Repository::load_from_file(tf.path()).await.unwrap() });
        (rt, ProductService::new(repo), tf)
    }

    #[test]
    fn update_logic_ok_and_oos_list() {
        let (rt, svc, _) = svc_with(json!({"products":[{"name":"N1","sku":"S1","price":10.0,"stock":5}]}));
        rt.block_on(async {
            let p = svc.update("S1", UpdateProduct{price: Some(dec!(12.5)), stock: Some(0)}).await.unwrap();
            assert_eq!(p.price, dec!(12.5));
            assert_eq!(p.stock, 0);
            let oos = svc.list_oos().await;
            assert_eq!(oos.len(), 1);
            assert_eq!(oos[0].sku, "S1");
        });
    }

    #[test]
    fn update_rejects_no_fields() {
        let (rt, svc, _) = svc_with(json!({"products":[{"name":"N1","sku":"S1","price":10.0,"stock":5}]}));
        let err = rt.block_on(async { svc.update("S1", UpdateProduct::default()).await.err().unwrap() });
        match err { AppError::BadRequest(msg) => assert!(msg.contains("Nothing")), _ => panic!("wrong error"), }
    }

    #[test]
    fn update_rejects_negative_price() {
        let (rt, svc, _) = svc_with(json!({"products":[{"name":"N1","sku":"S1","price":10.0,"stock":5}]}));
        let err = rt.block_on(async { svc.update("S1", UpdateProduct{ price: Some(dec!(-1.0)), stock: None }).await.err().unwrap() });
        match err { AppError::BadRequest(msg) => assert!(msg.contains("price")), _ => panic!("wrong error"), }
    }

    #[test]
    fn get_propagates_not_found() {
        let (rt, svc, _) = svc_with(json!({"products":[{"name":"N1","sku":"S1","price":10.0,"stock":5}]}));
        let err = rt.block_on(async { svc.get("NOPE").await.err().unwrap() });
        matches!(err, AppError::NotFound);
    }
}

