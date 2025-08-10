use serde::{Deserialize, Serialize};
use rust_decimal::Decimal;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Product {
    pub name: String,
    pub sku: String,
   #[serde(with = "rust_decimal::serde::float")]
    pub price: Decimal,
    pub stock: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProductList {
    pub products: Vec<Product>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal::dec;
    use serde_json::{json, Value};

    #[test]
    fn product_serde_roundtrip() {
        let p = Product { name: "Cap".into(), sku: "CAP-003".into(), price: dec!(12.0), stock: 7 };
        let s = serde_json::to_string(&p).unwrap();
        let back: Product = serde_json::from_str(&s).unwrap();
        assert_eq!(p, back);
    }

    #[test]
    fn product_list_deserializes_expected_shape() {
        let v: Value = json!({
            "products": [
                {"name":"Tee","sku":"TS-1","price":9.5,"stock":2},
                {"name":"Hoodie","sku":"HD-9","price":29.0,"stock":0}
            ]
        });
        let list: ProductList = serde_json::from_value(v).unwrap();
        assert_eq!(list.products.len(), 2);
        assert_eq!(list.products[1].sku, "HD-9");
        assert_eq!(list.products[1].stock, 0);
    }
}
