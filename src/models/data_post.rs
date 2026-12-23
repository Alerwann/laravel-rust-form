use laravel::model::{model};
use laravel::time::Timestamp;



#[model]

pub struct DataPost{
    pub id :i64,
    pub pseudo : String,
    pub commentaire : String,
    pub note : i16,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}
