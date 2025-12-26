use fake::Dummy;

/// A category of product that our business sells
#[derive(Debug, Dummy)]
pub enum ProductCategory {
    Ladder,
    Hammer,
}

#[derive(Debug, Dummy)]
pub struct Item {
    name: String,
    category: ProductCategory,
    quantity: u32,
}

impl Item {
    pub fn new(name: String, category: ProductCategory, quantity: u32) -> Item {
        super::talk_to_manager();
        Item {
            name,
            category,
            quantity,
        }
    }
}
