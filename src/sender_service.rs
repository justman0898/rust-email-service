use mockall::automock;
use crate::dtos::BrevoRequestDto;

#[cfg_attr(test, automock)]
#[async_trait::async_trait]
pub trait EmailSender {
    async fn send(&mut self, email_request: BrevoRequestDto);
}