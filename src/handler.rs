use crate::sender_service::EmailSender;
use crate::sender_service_impls::BrevoSender;
use reqwest::StatusCode;
use axum::{extract::State, Json};
use crate::dtos::{BrevoRequestDto, BrevoSenderInfo, SendEmailHttpRequest, SharedEmailSender};


pub async fn send_email_handler(
    State(sender): State<SharedEmailSender>,
    Json(payload): Json<SendEmailHttpRequest>

) -> (StatusCode, &'static str){

    let sender_email = {
        let sender_guard = sender.lock().await;
        sender_guard.brevo_sender.sender_email.clone()
    };
    
    let app_name = {
        payload.app_name.clone()
    };


    let brevo_info:BrevoSenderInfo = BrevoSenderInfo{
        email: sender_email.to_string(),
        name: app_name.to_string(),
    };

    let brevo_request: BrevoRequestDto = (payload, brevo_info).into();

    let mut sender_guard = sender.lock().await;
    sender_guard.send(brevo_request).await;

    (StatusCode::OK, "ok")

}