use serde::{Deserialize, Serialize};

use crate::domain::category::Category;
pub mod category {
    use super::*;

    #[derive(Debug, Serialize, Deserialize, Clone)]
    pub struct GetAllCategoriesRequest {
        pub parent_id: Option<usize>,
    }

    #[derive(Debug, Serialize, Deserialize, Clone)]
    pub struct GetAllCategoriesResponse {
        pub categories: Vec<Category>,
    }
}
