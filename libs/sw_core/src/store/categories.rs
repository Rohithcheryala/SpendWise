use crate::{
    api::category::{GetAllCategoriesRequest, GetAllCategoriesResponse},
    domain::category::Category,
};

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
