use log::info;
use reqwest::Client;
use crate::dtos;
use crate::dtos::{BrevoRequestDto, BrevoSenderRequest};
use crate::sender_service::{EmailSender};

#[derive(Debug)]
pub struct BrevoSender{
    pub brevo_sender: BrevoSenderRequest,
}

#[async_trait::async_trait]
impl EmailSender for BrevoSender {
    async fn send(&mut self, email_request: BrevoRequestDto){
        let client = self.brevo_sender.client.clone();
        let api_key = self.brevo_sender.api_key.clone();

        tokio::spawn(async move {
            let result = client.post("https://api.brevo.com/v3/smtp/email")
                .header("api-key", api_key)
                .json(&email_request)
                .send()
                .await?;

            result.error_for_status_ref()?;

            Ok::<(), anyhow::Error>(())

        });


    }
}

impl BrevoSender{
    pub fn new(api_key: String, sender_email: &String) -> BrevoSender{
        BrevoSender{
            brevo_sender: BrevoSenderRequest { client: Client::new(),
                api_key: api_key.to_string(),
                sender_email: sender_email.to_string()
            }
        }
    }
}


#[tokio::test]
async fn test_that_can_send_email_request(){

    let to:Vec<dtos::BrevoRecipient> = Vec::new();
    let email = dtos::BrevoRecipient{
        email: "jeffhardy0898@gmail.com".to_string(),
        name: Some("Chris".to_string()),
    };

    let json = BrevoRequestDto{
        sender: dtos::BrevoSenderInfo{email:"chrismatty0898@gmail.com".to_string(), name: "Justice".to_string()},
        to: vec![email],
        subject: "Rust".to_string(),
        html_content: "<html><head></head><body><p>Hello,</p>This is my first transactional email sent from Brevo.</p></body></html>".to_string(),
    };

    let mut sender =
        BrevoSender::new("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".to_string(), &json.sender.email.to_string());

    let result = sender.send(json).await;

    tokio::time::sleep(std::time::Duration::from_millis(10000)).await;

}