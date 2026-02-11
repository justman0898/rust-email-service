use axum::{
    routing::post,
    Router,
};
use std::net::SocketAddr;
use std::sync::Arc;
use tokio::sync::Mutex;

mod dtos;
mod handler;
mod sender_service;
mod sender_service_impls;

use dtos::SharedEmailSender;
use sender_service_impls::BrevoSender;
use handler::send_email_handler;


#[tokio::main]
async fn main() {
    let brevo_sender = BrevoSender::new(
        std::env::var("BREVO_API_KEY").expect("BREVO_API_KEY not set"),
        &std::env::var("SENDER_EMAIL_ADDRESS").expect("EMAIL_ADDRESS not set"),
    );

    let shared_sender: SharedEmailSender = Arc::new(Mutex::new(brevo_sender));

    let app = Router::new()
        .route("/emails/send", post(send_email_handler))
        .with_state(shared_sender);

    let addr = SocketAddr::from(([127, 0, 0, 1], 3000).into());
    println!("Server running at https://{}", addr);

    axum::Server::bind(&addr)
        .serve(app.into_make_service())
        .await
        .unwrap();
}
