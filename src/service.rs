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
    use crate::models::Product;
    use crate::repo::Repository;
    use std::{collections::HashMap, path::PathBuf};
    use tempfile::NamedTempFile;
    use tokio::runtime::Runtime;
    use serde_json::json;
    use std::io::Write;
    use rust_decimal::dec;

    #[test]
    fn update_logic_works() {
        let rt = Runtime::new().unwrap();
        rt.block_on(async {
            // Prepare temp JSON file
            let mut tf = NamedTempFile::new().unwrap();
            let data = json!({
                "products": [
                    {"name":"N1","sku":"S1","price":10.0,"stock":5}
                ]
            });
            write!(tf, "{}", serde_json::to_string(&data).unwrap()).unwrap();
            let repo = Repository::load_from_file(tf.path()).await.unwrap();
            let svc = ProductService::new(repo);
            // Update
            let p = svc.update("S1", UpdateProduct{price: Some(dec!(12.5)), stock: Some(0)}).await.unwrap();
            assert_eq!(p.price, dec!(12.5));
            assert_eq!(p.stock, 0);
            // OOS list includes S1
            let oos = svc.list_oos().await;
            assert_eq!(oos.len(), 1);
            assert_eq!(oos[0].sku, "S1");
        });
    }
}
