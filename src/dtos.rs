use std::sync::Arc;
use tokio::sync::Mutex;
use reqwest::Client;
use serde::{Deserialize, Serialize};
use crate::sender_service_impls::BrevoSender;

#[derive( Clone, Debug)]
pub struct BrevoSenderRequest{
    pub client: Client,
    pub api_key: String,
    pub sender_email: String,
}


#[derive( Clone, Debug, Deserialize, Serialize)]
pub struct BrevoRequestDto {
    pub sender: BrevoSenderInfo,
    pub to: Vec<BrevoRecipient>,
    pub subject: String,
    #[serde(rename = "htmlContent")]
    pub html_content: String,
}

#[derive( Clone, Debug, Deserialize, Serialize)]
pub struct BrevoSenderInfo{
    pub email: String,
    pub name: String,
}

#[derive( Clone, Debug, Deserialize, Serialize)]
pub struct BrevoRecipient{
    pub email: String,
    pub name: Option<String>,
}

#[derive( Clone, Debug, Deserialize, Serialize)]
pub struct SendEmailHttpRequest{
    pub app_name: String,
    pub to:String,
    pub to_name: Option<String>,
    pub subject: String,
    pub html_content: String,
}

impl From<(SendEmailHttpRequest, BrevoSenderInfo)> for BrevoRequestDto{
    fn from(
        value: (SendEmailHttpRequest, BrevoSenderInfo)
    ) -> Self {
        let (http_request, sender_info) = value;

        BrevoRequestDto{
            sender: sender_info,
            to: vec![
              BrevoRecipient{
                  email: http_request.to,
                  name: http_request.to_name,
              }
            ],
            subject: http_request.subject,
            html_content: http_request.html_content,
        }

    }
}

pub type SharedEmailSender = Arc<Mutex<BrevoSender>>;





























