mod handler;
mod router;
mod backend;

use handler::ProxyHandlerFactory;
use pgwire::tokio::process_socket;
use std::sync::Arc;
use tokio::net::TcpListener;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let listener = TcpListener::bind("0.0.0.0:5432").await?;
    println!("PostgreSQL proxy listening on 0.0.0.0:5432");

    let factory = Arc::new(ProxyHandlerFactory::new());

    loop {
        let (socket, _) = listener.accept().await?;
        let factory_clone = factory.clone();

        tokio::spawn(async move {
            if let Err(e) = process_socket(socket, None, factory_clone).await {
                eprintln!("Error processing socket: {}", e);
            }
        });
    }
}
