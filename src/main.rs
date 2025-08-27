use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Order {
    pub order_id: String,
    pub customer_id: String,
    pub items: Vec<OrderItem>,
    pub order_date: String, // Consider using a proper date/time type
    pub total_amount: f64,
    pub status: OrderStatus,
    pub shipping_address: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct OrderItem {
    pub product_id: String,
    pub quantity: i32,
    pub price: f64,
    pub discount: Option<f64>,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub enum OrderStatus {
    Pending,
    Processing,
    Shipped,
    Delivered,
    Cancelled,
}

use uuid::Uuid;

fn generate_order() -> Order {
    Order {
        order_id: Uuid::new_v4().to_string(),
        customer_id: "customer123".to_string(),
        items: vec![
            OrderItem {
                product_id: "product456".to_string(),
                quantity: 2,
                price: 25.0,
                discount: None
            },
            OrderItem {
                product_id: "product789".to_string(),
                quantity: 1,
                price: 50.0,
                discount:None,
            },
        ],
        order_date: "2024-01-01".to_string(),
        total_amount: 100.0,
        status: OrderStatus::Pending,
        shipping_address: "abc villa".to_string(),
    }
}

fn discount_price(order:&mut OrderItem, amount:f64) -> &mut OrderItem {

    let order_price = order.price;

    order.discount = Some(order_price - amount);

    order
}

fn main() {
    let mut order = generate_order();
    println!("{:?}", order);

    let mut order_item= &mut order.items[1];

    let discount_order = discount_price( order_item, 10.0);

    println!("order : {:?}", order);
}

