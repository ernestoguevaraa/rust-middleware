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

