use laravel::model::model;

use crate::core::layout::Size;

#[model]
pub struct PaperSize {
    pub id: i64,
    pub name: String,
    pub width_um: i32,
    pub height_um: i32,
}

impl PaperSize {
    pub fn size(&self) -> Size {
        Size::new(self.width_um.into(), self.height_um.into())
    }
}
