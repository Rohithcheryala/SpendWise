use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Category {
    id: usize,
    name: String,
}

// TODO: should request/response struct be in domain struct declaration file?
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct GetAllCategoriesRequest {
    pub parent_id: Option<usize>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct GetAllCategoriesResponse {
    categories: Vec<Category>,
}

pub async fn get_all_categories(req: GetAllCategoriesRequest) -> GetAllCategoriesResponse {
    GetAllCategoriesResponse {
        categories: vec![
            Category {
                id: 0,
                name: "Food".into(),
            },
            Category {
                id: 1,
                name: "Travel".into(),
            },
        ],
    }
}
