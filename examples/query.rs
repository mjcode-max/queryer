use queryer_core::query;
#[tokio::main]
async fn main() {
    let result = query("SELECT bits_transferred as b FROM file://1767939911_62.csv where bits_transferred = 5548947933").await.unwrap();
    println!("{:#?}", result);
}