use laravel::model::model;

use crate::core::layout::Size;

#[model]
pub struct CardFormat {
    pub id: i64,
    pub name: String,
    pub width_um: i32,
    pub height_um: i32,
    pub corner_radius_um: i32,
}

impl CardFormat {
    /// The migration creates the only format, and the user can edit it.
    pub async fn current() -> laravel::Result<Self> {
        Self::query().order_by(Self::id).first_or_fail().await
    }

    pub fn size(&self) -> Size {
        Size::new(self.width_um.into(), self.height_um.into())
    }
}
