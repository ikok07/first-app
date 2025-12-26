mod inventory;
mod orders;

use fake::{Fake, Faker};

use inventory::MANAGER as INVENTORY_MANAGER;
use orders::MANAGER as ORDERS_MANAGER;

/// This is the main function
fn main() {
    let fake_item: inventory::products::Item = Faker.fake();
    println!("{:?}", fake_item);
    println!("The manager of our products is {}", INVENTORY_MANAGER);
    println!("The manager of our orders is {}", ORDERS_MANAGER);
}
