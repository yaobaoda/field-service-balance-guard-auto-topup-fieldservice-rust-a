use std::env;
use std::process::Command;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DispatchStatus {
    Queued,
    Dispatched,
    FollowUpRequired,
}

#[derive(Debug, Clone)]
pub struct WorkOrder {
    pub id: String,
    pub photo_count: u32,
    pub technician_note: Option<String>,
    pub dispatch: DispatchStatus,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ServiceError {
    MissingApiKey,
    BalanceTooLow,
    InvalidResponse,
    Transport(String),
}

pub fn dispatch_decision(
    balance_usd: f64,
    minimum_usd: f64,
    order: &WorkOrder,
) -> Result<DispatchStatus, ServiceError> {
    if balance_usd < minimum_usd {
        return Err(ServiceError::BalanceTooLow);
    }
    if order.technician_note.is_some() {
        return Ok(DispatchStatus::FollowUpRequired);
    }
    Ok(DispatchStatus::Dispatched)
}

pub struct InfraiClient {
    key: String,
    base_url: String,
}

const AUTORECHARGE_CAPABILITY: &str = "account.autorecharge.configure";

impl InfraiClient {
    pub fn from_env() -> Result<Self, ServiceError> {
        let key = env::var("INFRAI_API_KEY").map_err(|_| ServiceError::MissingApiKey)?;
        Ok(Self {
            key,
            base_url: "https://api.infrai.cc".to_string(),
        })
    }

    async fn request(
        &self,
        method: &str,
        path: &str,
        body: Option<&str>,
    ) -> Result<String, ServiceError> {
        let mut command = Command::new("curl");
        command.args([
            "--silent",
            "--show-error",
            "--fail-with-body",
            "--max-time",
            "30",
            "--request",
            method,
            "--header",
            &format!("Authorization: Bearer {}", self.key),
            "--header",
            "Accept: application/json",
        ]);
        if let Some(body) = body {
            command.args(["--header", "Content-Type: application/json", "--data", body]);
        }
        let output = command
            .arg(format!("{}{}", self.base_url, path))
            .output()
            .map_err(|error| ServiceError::Transport(error.to_string()))?;
        if output.status.success() {
            String::from_utf8(output.stdout).map_err(|_| ServiceError::InvalidResponse)
        } else {
            let detail = String::from_utf8_lossy(&output.stderr).trim().to_string();
            Err(ServiceError::Transport(if detail.is_empty() {
                format!("curl exited with {}", output.status)
            } else {
                detail
            }))
        }
    }

    pub async fn balance(&self) -> Result<String, ServiceError> {
        let envelope = self.request("GET", "/v1/account/balance", None).await?;
        decode_envelope(&envelope)
    }

    pub async fn configure_autorecharge(
        &self,
        trigger_balance: f64,
        recharge_amount: f64,
    ) -> Result<String, ServiceError> {
        let _capability = AUTORECHARGE_CAPABILITY;
        let body = format!(
            "{{\"trigger_balance\":{},\"recharge_amount\":{}}}",
            trigger_balance, recharge_amount
        );
        let envelope = self
            .request("PUT", "/v1/account/autorecharge/configure", Some(&body))
            .await?;
        decode_envelope(&envelope)
    }

    pub async fn send_follow_up(
        &self,
        to: &str,
        subject: &str,
        body: &str,
    ) -> Result<String, ServiceError> {
        let payload = format!(
            "{{\"to\":\"{}\",\"subject\":\"{}\",\"body\":\"{}\"}}",
            to, subject, body
        );
        let envelope = self
            .request("POST", "/v1/email/send", Some(&payload))
            .await?;
        decode_envelope(&envelope)
    }
}

fn decode_envelope(envelope: &str) -> Result<String, ServiceError> {
    if envelope.contains("\"ok\":true") {
        Ok(envelope.to_string())
    } else {
        Err(ServiceError::InvalidResponse)
    }
}

pub async fn run_order(
    client: &InfraiClient,
    order: &WorkOrder,
    balance_usd: f64,
) -> Result<DispatchStatus, ServiceError> {
    let status = dispatch_decision(balance_usd, 5.0, order)?;
    if status == DispatchStatus::FollowUpRequired {
        let recipient = env::var("INFRAI_EMAIL_TO").map_err(|_| {
            ServiceError::Transport("INFRAI_EMAIL_TO is required for follow-up email".into())
        })?;
        client
            .send_follow_up(
                &recipient,
                "Technician follow-up",
                "Review the attached work-order photos.",
            )
            .await?;
    }
    Ok(status)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn low_balance_keeps_work_order_from_dispatching() {
        let order = WorkOrder {
            id: "WO-1042".into(),
            photo_count: 3,
            technician_note: None,
            dispatch: DispatchStatus::Queued,
        };
        assert_eq!(
            dispatch_decision(4.99, 5.0, &order),
            Err(ServiceError::BalanceTooLow)
        );
    }
}
