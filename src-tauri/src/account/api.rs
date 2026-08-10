use std::{sync::Once, time::Duration};

use serde::Deserialize;

use crate::{AppError, AppResult};

/// Autoridade unica de identidade e de direito de uso.
pub const DEFAULT_BASE_URL: &str = "https://aioson.com";

const REQUEST_TIMEOUT: Duration = Duration::from_secs(20);
const CONNECT_TIMEOUT: Duration = Duration::from_secs(10);
const USER_AGENT: &str = concat!("AiosonCapture/", env!("CARGO_PKG_VERSION"));

/// Resposta de `POST /api/auth/token`.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SignInResponse {
    pub token: String,
    pub user_id: String,
    pub email: String,
    #[serde(default)]
    pub plan: Option<String>,
}

/// Resposta de `GET /api/app-auth/me`, que ja usa snake_case.
#[derive(Debug, Clone, Deserialize)]
pub struct AccountProfile {
    pub user_id: String,
    pub email: String,
    #[serde(default)]
    pub plan: Option<String>,
}

/// Cliente HTTPS do processo nativo. O webview nunca fala com o aioson.com:
/// a CSP continua sem host remoto em `connect-src` (AC-SIGNIN-04).
#[derive(Debug)]
pub struct AccountApi {
    base_url: String,
    client: reqwest::Client,
}

impl AccountApi {
    pub fn new(base_url: &str) -> AppResult<Self> {
        validate_base_url(base_url)?;
        install_crypto_provider();
        let client = reqwest::Client::builder()
            .timeout(REQUEST_TIMEOUT)
            .connect_timeout(CONNECT_TIMEOUT)
            .user_agent(USER_AGENT)
            .build()
            .map_err(|_| AppError::internal("O cliente HTTPS não pôde ser criado."))?;
        Ok(Self {
            base_url: base_url.trim().trim_end_matches('/').to_string(),
            client,
        })
    }

    /// Troca email e senha pelo `ApiToken` persistente do aioson.com. O rotulo
    /// identifica o app e a maquina para que o usuario reconheca e revogue o
    /// token pelo painel do site (AC-SIGNIN-05).
    pub async fn sign_in(
        &self,
        email: &str,
        password: &str,
        label: &str,
    ) -> AppResult<SignInResponse> {
        let response = self
            .client
            .post(format!("{}/api/auth/token", self.base_url))
            .json(&serde_json::json!({
                "email": email,
                "password": password,
                "label": label,
            }))
            .send()
            .await
            .map_err(|_| service_unavailable())?;

        let status = response.status().as_u16();
        if !response.status().is_success() {
            return Err(sign_in_error(status));
        }
        response
            .json::<SignInResponse>()
            .await
            .map_err(|_| unexpected_payload())
    }

    /// Le a conta associada ao token. E o mesmo caminho usado para confirmar uma
    /// sessao restaurada do disco.
    pub async fn fetch_profile(&self, token: &str) -> AppResult<AccountProfile> {
        let response = self
            .client
            .get(format!("{}/api/app-auth/me", self.base_url))
            .bearer_auth(token)
            .send()
            .await
            .map_err(|_| service_unavailable())?;

        let status = response.status().as_u16();
        if !response.status().is_success() {
            return Err(profile_error(status));
        }
        response
            .json::<AccountProfile>()
            .await
            .map_err(|_| unexpected_payload())
    }
}

/// AC-SIGNIN-02: credencial invalida, conta inativa e servidor indisponivel
/// produzem codigos distintos. A mensagem de credencial nao revela se o email
/// existe, entao nao serve para enumerar contas.
pub fn sign_in_error(status: u16) -> AppError {
    match status {
        400 => AppError::new(
            "invalid_request",
            "Informe o email e a senha da sua conta aioson.com.",
            true,
        ),
        401 => AppError::new("invalid_credentials", "Email ou senha inválidos.", true),
        403 => account_inactive(),
        429 => rate_limited(),
        _ => service_unavailable(),
    }
}

/// A credencial recusada na leitura do perfil encerra a sessao; indisponibilidade
/// do servidor, nao.
pub fn profile_error(status: u16) -> AppError {
    match status {
        401 => AppError::new(
            "credential_revoked",
            "O aioson.com recusou a credencial deste app. Entre novamente.",
            true,
        ),
        403 => account_inactive(),
        429 => rate_limited(),
        _ => service_unavailable(),
    }
}

pub fn service_unavailable() -> AppError {
    AppError::new(
        "service_unavailable",
        "O aioson.com não respondeu. Verifique a conexão e tente novamente.",
        true,
    )
}

fn account_inactive() -> AppError {
    AppError::new(
        "account_inactive",
        "Esta conta não está ativa no aioson.com. Abra o site para regularizar.",
        true,
    )
}

fn rate_limited() -> AppError {
    AppError::new(
        "rate_limited",
        "Muitas tentativas seguidas. Aguarde um instante e tente novamente.",
        true,
    )
}

fn unexpected_payload() -> AppError {
    AppError::new(
        "unexpected_response",
        "O aioson.com respondeu em um formato que este app não reconhece.",
        true,
    )
}

/// AC-SIGNIN-04: o trafego externo sai por HTTPS. Um endereco local sem TLS so e
/// aceito em build de debug, para desenvolver contra uma copia local do site.
pub fn validate_base_url(base_url: &str) -> AppResult<()> {
    let normalized = base_url.trim().to_ascii_lowercase();
    if normalized.starts_with("https://") {
        return Ok(());
    }
    if cfg!(debug_assertions)
        && (normalized.starts_with("http://localhost")
            || normalized.starts_with("http://127.0.0.1"))
    {
        return Ok(());
    }
    Err(AppError::new(
        "insecure_endpoint",
        "A comunicação com o aioson.com precisa sair por HTTPS.",
        false,
    ))
}

/// Origem unica que o app abre no navegador padrao. O webview pede a abertura,
/// mas quem decide o destino e o processo nativo: sem allowlist, um comando de
/// "abrir URL" viraria um caminho generico para qualquer endereco.
pub fn allowed_external_url(url: &str) -> bool {
    let normalized = url.trim();
    if normalized.len() > 512 || normalized.contains(['\n', '\r', '\\', '@']) {
        return false;
    }
    let lowercase = normalized.to_ascii_lowercase();
    lowercase == DEFAULT_BASE_URL || lowercase.starts_with(&format!("{DEFAULT_BASE_URL}/"))
}

/// Rotulo do `ApiToken` criado no site: identifica o produto e a maquina.
pub fn session_label(machine_name: &str) -> String {
    let machine = machine_name.trim();
    if machine.is_empty() {
        "Aioson Capture".to_string()
    } else {
        format!("Aioson Capture · {machine}")
    }
}

pub fn machine_name() -> String {
    std::env::var("COMPUTERNAME")
        .or_else(|_| std::env::var("HOSTNAME"))
        .unwrap_or_default()
}

/// O reqwest usa `rustls` sem provedor embutido: o provedor precisa ser
/// instalado uma vez no processo antes do primeiro cliente.
fn install_crypto_provider() {
    static PROVIDER: Once = Once::new();
    PROVIDER.call_once(|| {
        let _ = rustls::crypto::ring::default_provider().install_default();
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    /// AC-SUBSCRIBER-GATE-AUTOSTART-SIGNIN-02: tres caminhos de erro distintos.
    #[test]
    fn distinguishes_bad_credentials_inactive_account_and_unavailable_server() {
        assert_eq!(sign_in_error(401).code, "invalid_credentials");
        assert_eq!(sign_in_error(403).code, "account_inactive");
        assert_eq!(sign_in_error(503).code, "service_unavailable");
        assert_eq!(sign_in_error(500).code, "service_unavailable");
        assert_eq!(sign_in_error(400).code, "invalid_request");
        assert_eq!(sign_in_error(429).code, "rate_limited");

        let messages = [401, 403, 503]
            .map(|status| sign_in_error(status).message)
            .to_vec();
        let mut unique = messages.clone();
        unique.sort();
        unique.dedup();
        assert_eq!(unique.len(), messages.len());
    }

    /// AC-SUBSCRIBER-GATE-AUTOSTART-SIGNIN-02: a recusa nao revela se o email existe.
    #[test]
    fn keeps_the_credential_message_free_of_account_enumeration() {
        let message = sign_in_error(401).message.to_lowercase();
        assert!(message.contains("email ou senha"));
        for leak in ["não encontrado", "nao encontrado", "não existe", "cadastr"] {
            assert!(!message.contains(leak), "vazou enumeração: {leak}");
        }
    }

    /// Credencial recusada encerra a sessao; indisponibilidade preserva o estado.
    #[test]
    fn separates_a_refused_credential_from_an_unreachable_server() {
        assert_eq!(profile_error(401).code, "credential_revoked");
        assert_eq!(profile_error(403).code, "account_inactive");
        assert_eq!(profile_error(429).code, "rate_limited");
        assert_eq!(profile_error(503).code, "service_unavailable");
    }

    /// AC-SUBSCRIBER-GATE-AUTOSTART-SIGNIN-04: nada sai sem TLS.
    #[test]
    fn refuses_a_base_url_without_tls() {
        assert!(validate_base_url(DEFAULT_BASE_URL).is_ok());
        assert!(validate_base_url("https://aioson.com/").is_ok());
        assert_eq!(
            validate_base_url("http://aioson.com").unwrap_err().code,
            "insecure_endpoint"
        );
        assert_eq!(
            validate_base_url("ftp://aioson.com").unwrap_err().code,
            "insecure_endpoint"
        );
    }

    /// AC-SUBSCRIBER-GATE-AUTOSTART-SIGNIN-05: o rotulo identifica app e maquina.
    #[test]
    fn labels_the_token_with_the_product_and_the_machine() {
        assert_eq!(session_label("DESKTOP-A1B2"), "Aioson Capture · DESKTOP-A1B2");
        assert_eq!(session_label("  "), "Aioson Capture");
    }

    /// O webview so consegue pedir a abertura do proprio aioson.com.
    #[test]
    fn only_opens_the_aioson_origin_in_the_default_browser() {
        assert!(allowed_external_url("https://aioson.com"));
        assert!(allowed_external_url("https://aioson.com/pricing"));
        assert!(allowed_external_url("https://aioson.com/dashboard?tab=tokens"));

        assert!(!allowed_external_url("https://aioson.com.evil.test/pricing"));
        assert!(!allowed_external_url("https://evil.test/https://aioson.com"));
        assert!(!allowed_external_url("http://aioson.com/pricing"));
        assert!(!allowed_external_url("https://user@aioson.com/"));
        assert!(!allowed_external_url("file:///C:/Windows/System32"));
        assert!(!allowed_external_url("https://aioson.com/a\r\nb"));
    }
}
