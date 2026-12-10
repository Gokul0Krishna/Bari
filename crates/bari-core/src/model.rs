use rusdantic::{prelude::*, types::string};

#[derive(Debug, Clone, Rusdantic)]
pub struct BasicInput {
    #[rusdantic(trim, length(min = 1, max = 255))]
    pub id: String,

    #[rusdantic(trim, length(min = 1, max = 255))]
    pub loc: String,

    #[rusdantic(trim, length(min = 1, max = 120))]
    pub name: String,

    #[rusdantic(range(min = 1))]
    pub page_no: i32,
}
