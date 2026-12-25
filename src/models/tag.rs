use laravel::model::{create, model};
use laravel::time::Timestamp;

use crate::core::cards::tag_key;

#[model]
pub struct Tag {
    pub id: i64,
    pub name: String,
    #[serde(skip)]
    pub name_key: String,
    #[serde(skip)]
    pub created_at: Timestamp,
    #[serde(skip)]
    pub updated_at: Timestamp,
}

impl Tag {
    /// Existing tags keep their spelling, so "Állatok" and "állatok" are the same tag.
    pub async fn ids_for(names: &[String]) -> laravel::Result<Vec<i64>> {
        let mut ids = Vec::with_capacity(names.len());

        for name in names {
            let name_key = tag_key(name);

            let tag = match Tag::first_where(Tag::name_key.eq(&name_key)).await? {
                Some(tag) => tag,
                None => create!(Tag { name, name_key }).await?,
            };

            ids.push(tag.id);
        }

        Ok(ids)
    }
}
