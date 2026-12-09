use kosta_backend::{app, listen_addr};

#[tokio::main]
async fn main() {
    let addr = listen_addr(std::env::var("HTTP_ADDR").ok().as_deref());
    let listener = tokio::net::TcpListener::bind(&addr)
        .await
        .expect("gagal membuka alamat");
    println!("kosta api mendengarkan di {addr}");
    axum::serve(listener, app()).await.expect("server berhenti");
}
