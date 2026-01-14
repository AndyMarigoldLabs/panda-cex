use matching_engine::order_book::size_report;

fn main() {
    let report = size_report();
    println!("Order: {} bytes", report.order);
    println!("OrderCore: {} bytes", report.order_core);
    println!("OrderMeta: {} bytes", report.order_meta);
    println!("PriceLevel: {} bytes", report.price_level);
}
