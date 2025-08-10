use crate::{error::{AppError, AppResult}, models::{Product, ProductList}};
use serde_json::json;
use std::{collections::HashMap, path::{Path, PathBuf}, sync::Arc};
use tokio::{fs, sync::RwLock};

#[derive(Clone)]
pub struct Repository {
    map: Arc<RwLock<HashMap<String, Product>>>,
    file: Arc<PathBuf>,
}

impl Repository {
    pub async fn load_from_file<P: AsRef<Path>>(path: P) -> AppResult<Self> {
        let file = path.as_ref().to_path_buf();
        let bytes = fs::read(&file).await.map_err(|e| AppError::Storage(e.to_string()))?;
        let list: ProductList = serde_json::from_slice(&bytes)
            .map_err(|e| AppError::Storage(format!("Invalid JSON: {e}")))?;
        let mut map = HashMap::new();
        for p in list.products {
            map.insert(p.sku.clone(), p);
        }
        Ok(Self {
            map: Arc::new(RwLock::new(map)),
            file: Arc::new(file),
        })
    }

    pub async fn get(&self, sku: &str) -> AppResult<Product> {
        let guard = self.map.read().await;
        guard.get(sku).cloned().ok_or(AppError::NotFound)
    }

    pub async fn list_out_of_stock(&self) -> Vec<Product> {
        let guard = self.map.read().await;
        guard.values().filter(|p| p.stock == 0).cloned().collect()
    }

    pub async fn upsert(&self, product: Product) -> AppResult<Product> {
        {
            let mut guard = self.map.write().await;
            guard.insert(product.sku.clone(), product.clone());
        }
        self.persist().await?;
        Ok(product)
    }

    pub async fn update<F>(&self, sku: &str, mut f: F) -> AppResult<Product>
    where
        F: FnMut(&mut Product),
    {
        {
            let mut guard = self.map.write().await;
            let p = guard.get_mut(sku).ok_or(AppError::NotFound)?;
            f(p);
        }
        self.persist().await?;
        self.get(sku).await
    }

    async fn persist(&self) -> AppResult<()> {
        // Atomic write: write to temp then rename
        let guard = self.map.read().await;
        let products: Vec<_> = guard.values().cloned().collect();
        drop(guard);

        let list = json!({ "products": products });
        let pretty = serde_json::to_string_pretty(&list).map_err(|e| AppError::Internal)?;

        let tmp_path = self.file.with_extension("json.tmp");
        fs::write(&tmp_path, pretty).await.map_err(|e| AppError::Storage(e.to_string()))?;
        fs::rename(&tmp_path, &*self.file).await.map_err(|e| AppError::Storage(e.to_string()))?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal::dec;
    use serde_json::json;
    use std::io::Write;
    use tempfile::NamedTempFile;
    use tokio::runtime::Runtime;

    fn bootstrap_repo(json: serde_json::Value) -> (Runtime, Repository, NamedTempFile) {
        let rt = Runtime::new().unwrap();
        let mut tf = NamedTempFile::new().unwrap();
        write!(tf, "{}", serde_json::to_string(&json).unwrap()).unwrap();
        let repo = rt.block_on(async { Repository::load_from_file(tf.path()).await.unwrap() });
        (rt, repo, tf)
    }

    #[test]
    fn load_and_get() {
        let data = json!({"products":[{"name":"Tee","sku":"S1","price":10.0,"stock":5}]});
        let (rt, repo, _) = bootstrap_repo(data);
        let p = rt.block_on(async { repo.get("S1").await.unwrap() });
        assert_eq!(p.name, "Tee");
        assert_eq!(p.stock, 5);

        let err = rt.block_on(async { repo.get("NOPE").await.err().unwrap() });
        matches!(err, AppError::NotFound);
    }

    #[test]
    fn list_out_of_stock_filters_zero() {
        let data = json!({"products":[
            {"name":"A","sku":"A1","price":1.0,"stock":0},
            {"name":"B","sku":"B1","price":2.0,"stock":3}
        ]});
        let (rt, repo, _) = bootstrap_repo(data);
        let oos = rt.block_on(async { repo.list_out_of_stock().await });
        assert_eq!(oos.len(), 1);
        assert_eq!(oos[0].sku, "A1");
    }

    #[test]
    fn upsert_persists() {
        let data = json!({"products":[{"name":"A","sku":"A1","price":1.0,"stock":0}]});
        let (rt, repo, file) = bootstrap_repo(data);

        rt.block_on(async {
            let _ = repo.upsert(Product {
                name: "B".into(), sku: "B1".into(), price: dec!(2.5), stock: 10
            }).await.unwrap();

            // Reload from disk to ensure atomic persist happened
            let bytes = fs::read(file.path()).await.unwrap();
            let list: ProductList = serde_json::from_slice(&bytes).unwrap();
            assert!(list.products.iter().any(|p| p.sku == "B1" && p.stock == 10));
        });
    }

    #[test]
    fn update_mutates_and_persists() {
        let data = json!({"products":[{"name":"A","sku":"A1","price":1.0,"stock":5}]});
        let (rt, repo, file) = bootstrap_repo(data);

        rt.block_on(async {
            let out = repo.update("A1", |p| { p.price = dec!(3.3); p.stock = 0; }).await.unwrap();
            assert_eq!(out.price, dec!(3.3));
            assert_eq!(out.stock, 0);

            let bytes = fs::read(file.path()).await.unwrap();
            let list: ProductList = serde_json::from_slice(&bytes).unwrap();
            let a1 = list.products.iter().find(|p| p.sku == "A1").unwrap();
            assert_eq!(a1.price, dec!(3.3));
            assert_eq!(a1.stock, 0);
        });
    }
}
