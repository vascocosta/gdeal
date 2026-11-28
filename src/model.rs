use serde::{Deserialize, Serialize};

#[derive(Default, Debug, Serialize, Deserialize)]
pub struct Store {
    #[serde(rename = "storeID")]
    pub store_id: String,
    #[serde(rename = "storeName")]
    pub store_name: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Deal {
    pub title: String,
    #[serde(rename = "storeID")]
    pub store_id: String,
    #[serde(rename = "salePrice")]
    pub sale_price: String,
    #[serde(rename = "normalPrice")]
    pub normal_price: String,
}
