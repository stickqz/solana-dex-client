use serde::Serialize;
use chrono::Utc;
use tokio::net::UdpSocket;
use std::sync::Arc;
use tokio::sync::OnceCell;

static RESPONSE_SOCKET: OnceCell<Arc<UdpSocket>> = OnceCell::const_new();

fn get_current_timestamp() -> String {
    Utc::now().to_rfc3339()
}
#[derive(Debug, Serialize)]
pub struct LoginResponse {
    pub chain: String,
    pub account_name: String,
    pub status: String,
    pub message: String,
    pub wallet_address: Option<String>,
    pub error_code: Option<String>,
    pub timestamp: String,
}

#[derive(Debug, Serialize)]
pub struct SwapResponse {
    pub chain: String,
    pub account_name: String,
    pub dex: String,           // NEW
    pub status: String,
    pub signature: String,
    pub message: String,
    pub timestamp: String,     // NEW
}

#[derive(Debug, Serialize)]
#[serde(tag = "response_type")]
pub enum ResponseMessage {
    #[serde(rename = "login")]
    Login(LoginResponse),
    #[serde(rename = "swap")]
    Swap(SwapResponse),
    #[serde(rename = "error")]
    Error {
        message: String,
        timestamp: String,
    },
}

#[derive(Debug, Serialize)]
pub struct ApiResponseMessage {
    pub udp_id: String,
    pub data: ResponseMessage,
}

pub async fn send_json_response_udp(
    response: &ApiResponseMessage,
    host: &str,
    port: u16,
) -> anyhow::Result<()> {
    let json = serde_json::to_string(response)?;
    let addr = format!("{}:{}", host, port);
    
    // Initialize the socket if not already done
    let socket = RESPONSE_SOCKET.get_or_init(|| async {
        Arc::new(UdpSocket::bind("0.0.0.0:0").await.unwrap())
    }).await;
    
    socket.as_ref().send_to(json.as_bytes(), &addr).await?;
    Ok(())
}

pub fn create_login_response(
    udp_id: String,
    chain: String,
    account_name: String,
    status: &str,
    message: &str,
) -> ApiResponseMessage {
    ApiResponseMessage {
        udp_id,
        data: ResponseMessage::Login(LoginResponse {
            chain,
            account_name,
            status: status.to_string(),
            message: message.to_string(),
            wallet_address: None, // Will be set by caller if needed
            error_code: None,     // Will be set by caller if needed
            timestamp: get_current_timestamp(),
        }),
    }
}

pub fn create_login_response_with_details(
    udp_id: String,
    chain: String,
    account_name: String,
    status: &str,
    message: &str,
    wallet_address: Option<String>,
    error_code: Option<String>,
) -> ApiResponseMessage {
    ApiResponseMessage {
        udp_id,
        data: ResponseMessage::Login(LoginResponse {
            chain,
            account_name,
            status: status.to_string(),
            message: message.to_string(),
            wallet_address,
            error_code,
            timestamp: get_current_timestamp(),
        }),
    }
}

pub fn create_swap_response(
    udp_id: String,
    chain: String,
    account_name: String,
    dex: String,
    signature: String,
    status: &str,
    message: &str,
) -> ApiResponseMessage {
    ApiResponseMessage {
        udp_id,
        data: ResponseMessage::Swap(SwapResponse {
            chain,
            account_name,
            dex,
            status: status.to_string(),
            signature,
            message: message.to_string(),
            timestamp: get_current_timestamp(),
        }),
    }
}
