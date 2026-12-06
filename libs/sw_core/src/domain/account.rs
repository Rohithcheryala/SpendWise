use uuid::Uuid;

pub struct Account {
    pub id: Uuid,
    pub name: String,
    pub account_class: String, // TODO: Create ENUM asset, liability, equity, income, expense
    pub sub_type: String,      // TODO: Create ENUM savings, cash, credit card, etc.
    parent_id: Option<Uuid>,
    is_system: bool,
    pub is_archived: bool,
    pub opening_balance: i64,
}
