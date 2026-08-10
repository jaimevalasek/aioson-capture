pub mod api;
pub mod store;

use std::{
    path::PathBuf,
    sync::{Mutex, MutexGuard},
};

use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, Runtime};

use crate::{AppError, AppResult};

pub const ACCOUNT_CHANGED_EVENT: &str = "account-changed";
/// Espelha `userPlan(null)` do aioson.com, que normaliza plano ausente para "free".
const FALLBACK_PLAN: &str = "free";

/// Ciclo de vida da sessao AIOSON. `Revoked` distingue "o servidor recusou a
/// credencial" de um logout deliberado, porque as duas saidas pedem acoes
/// diferentes do usuario.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum SessionState {
    #[default]
    SignedOut,
    Connected,
    Revoked,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ConnectedAccount {
    pub user_id: String,
    pub email: String,
    pub plan: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AccountState {
    pub session: SessionState,
    pub account: Option<ConnectedAccount>,
}

#[derive(Debug, Default)]
struct Session {
    state: SessionState,
    /// Fica somente em memoria; o disco guarda a versao protegida por DPAPI.
    token: Option<String>,
    account: Option<ConnectedAccount>,
}

/// Estado residente da conta, no mesmo padrao de leitura barata do `RuntimeState`.
#[derive(Debug, Default)]
pub struct AccountRuntime {
    session: Mutex<Session>,
}

impl AccountRuntime {
    pub fn snapshot(&self) -> AppResult<AccountState> {
        let session = lock(&self.session)?;
        Ok(AccountState {
            session: session.state,
            account: session.account.clone(),
        })
    }

    pub fn token(&self) -> AppResult<Option<String>> {
        Ok(lock(&self.session)?.token.clone())
    }

    fn connect(&self, token: String, account: ConnectedAccount) -> AppResult<AccountState> {
        let mut session = lock(&self.session)?;
        session.state = SessionState::Connected;
        session.token = Some(token);
        session.account = Some(account.clone());
        Ok(AccountState {
            session: SessionState::Connected,
            account: Some(account),
        })
    }

    fn disconnect(&self, state: SessionState) -> AppResult<AccountState> {
        let mut session = lock(&self.session)?;
        session.state = state;
        session.token = None;
        session.account = None;
        Ok(AccountState {
            session: state,
            account: None,
        })
    }
}

fn lock<T>(mutex: &Mutex<T>) -> AppResult<MutexGuard<'_, T>> {
    mutex
        .lock()
        .map_err(|_| AppError::internal("O estado da conta precisa ser reiniciado."))
}

pub fn account_directory<R: Runtime>(app: &AppHandle<R>) -> AppResult<PathBuf> {
    let root = app.path().app_local_data_dir().map_err(|_| {
        AppError::file_unavailable("O diretório local do usuário não está disponível.")
    })?;
    Ok(store::account_directory(&root))
}

pub fn state<R: Runtime>(app: &AppHandle<R>) -> AppResult<AccountState> {
    app.state::<AccountRuntime>().snapshot()
}

/// Restaura a sessao gravada sem tocar a rede: o boot nunca espera o aioson.com.
pub fn restore<R: Runtime>(app: &AppHandle<R>) {
    let Ok(directory) = account_directory(app) else {
        return;
    };
    let Some(credential) = store::load(&directory) else {
        return;
    };
    let account = ConnectedAccount {
        user_id: credential.user_id,
        email: credential.email,
        plan: credential.plan,
    };
    let _ = app.state::<AccountRuntime>().connect(credential.token, account);
}

/// Confirma a sessao restaurada em segundo plano. Recusa explicita do servidor
/// encerra a sessao; qualquer outra falha preserva o que estava gravado, porque
/// estar sem rede nao e o mesmo que ter a credencial revogada.
pub fn confirm_restored_session<R: Runtime>(app: &AppHandle<R>) {
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        let token = match app.state::<AccountRuntime>().token() {
            Ok(Some(token)) => token,
            _ => return,
        };
        let Ok(client) = api::AccountApi::new(api::DEFAULT_BASE_URL) else {
            return;
        };
        match client.fetch_profile(&token).await {
            Ok(profile) => {
                let _ = adopt_profile(&app, token, profile);
            }
            Err(error) if error.code == "credential_revoked" => {
                let _ = revoke(&app);
            }
            Err(_) => {}
        }
    });
}

/// Entrada com email e senha. Nenhuma sessao parcial e gravada: qualquer falha
/// retorna antes de tocar o disco e antes de publicar estado (AC-SIGNIN-02).
pub async fn sign_in<R: Runtime>(
    app: &AppHandle<R>,
    email: &str,
    password: &str,
) -> AppResult<AccountState> {
    let email = email.trim().to_ascii_lowercase();
    if email.is_empty() || password.is_empty() {
        return Err(AppError::new(
            "invalid_request",
            "Informe o email e a senha da sua conta aioson.com.",
            true,
        ));
    }

    let client = api::AccountApi::new(api::DEFAULT_BASE_URL)?;
    let label = api::session_label(&api::machine_name());
    let signed = client.sign_in(&email, password, &label).await?;
    // Confirma a credencial recem-criada pelo mesmo caminho da revalidacao.
    let profile = client.fetch_profile(&signed.token).await?;
    adopt_profile(app, signed.token, profile)
}

pub fn sign_out<R: Runtime>(app: &AppHandle<R>) -> AppResult<AccountState> {
    let directory = account_directory(app)?;
    store::clear(&directory)?;
    let state = app
        .state::<AccountRuntime>()
        .disconnect(SessionState::SignedOut)?;
    publish(app, &state);
    Ok(state)
}

/// Credencial recusada pelo servidor: o que esta no disco sai junto.
pub fn revoke<R: Runtime>(app: &AppHandle<R>) -> AppResult<AccountState> {
    if let Ok(directory) = account_directory(app) {
        let _ = store::clear(&directory);
    }
    let state = app
        .state::<AccountRuntime>()
        .disconnect(SessionState::Revoked)?;
    publish(app, &state);
    Ok(state)
}

fn adopt_profile<R: Runtime>(
    app: &AppHandle<R>,
    token: String,
    profile: api::AccountProfile,
) -> AppResult<AccountState> {
    let account = ConnectedAccount {
        user_id: profile.user_id,
        email: profile.email,
        plan: profile.plan.unwrap_or_else(|| FALLBACK_PLAN.to_string()),
    };
    let directory = account_directory(app)?;
    store::save(
        &directory,
        &store::StoredCredential {
            token: token.clone(),
            user_id: account.user_id.clone(),
            email: account.email.clone(),
            plan: account.plan.clone(),
        },
    )?;
    let state = app.state::<AccountRuntime>().connect(token, account)?;
    publish(app, &state);
    Ok(state)
}

fn publish<R: Runtime>(app: &AppHandle<R>, state: &AccountState) {
    let _ = app.emit(ACCOUNT_CHANGED_EVENT, state);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn account() -> ConnectedAccount {
        ConnectedAccount {
            user_id: "clx0a1b2c3d4e5f6g7h8".to_string(),
            email: "dev@exemplo.com".to_string(),
            plan: "dev".to_string(),
        }
    }

    /// AC-SUBSCRIBER-GATE-AUTOSTART-SIGNIN-01: conectar publica a conta ativa.
    #[test]
    fn starts_without_a_session_and_reports_the_connected_account() {
        let runtime = AccountRuntime::default();
        let initial = runtime.snapshot().expect("snapshot");
        assert_eq!(initial.session, SessionState::SignedOut);
        assert!(initial.account.is_none());

        let connected = runtime
            .connect("token-secreto".to_string(), account())
            .expect("connect");
        assert_eq!(connected.session, SessionState::Connected);
        assert_eq!(connected.account, Some(account()));
        assert_eq!(runtime.token().expect("token").as_deref(), Some("token-secreto"));
    }

    /// AC-SUBSCRIBER-GATE-AUTOSTART-SIGNIN-03: sair descarta a credencial da memoria.
    #[test]
    fn signing_out_drops_the_token_and_the_account() {
        let runtime = AccountRuntime::default();
        runtime
            .connect("token-secreto".to_string(), account())
            .expect("connect");

        let state = runtime.disconnect(SessionState::SignedOut).expect("disconnect");
        assert_eq!(state.session, SessionState::SignedOut);
        assert!(state.account.is_none());
        assert!(runtime.token().expect("token").is_none());
    }

    /// A recusa do servidor e um estado proprio, distinto de um logout deliberado.
    #[test]
    fn a_refused_credential_is_not_the_same_state_as_a_deliberate_sign_out() {
        let runtime = AccountRuntime::default();
        runtime
            .connect("token-secreto".to_string(), account())
            .expect("connect");

        let state = runtime.disconnect(SessionState::Revoked).expect("disconnect");
        assert_eq!(state.session, SessionState::Revoked);
        assert_ne!(state.session, SessionState::SignedOut);
        assert!(runtime.token().expect("token").is_none());
    }

    /// O estado exposto ao webview nunca carrega o token.
    #[test]
    fn never_serializes_the_token_to_the_webview() {
        let runtime = AccountRuntime::default();
        let state = runtime
            .connect("token-secreto".to_string(), account())
            .expect("connect");
        let json = serde_json::to_string(&state).expect("serialize");
        assert!(!json.contains("token-secreto"));
        assert!(json.contains("\"session\":\"connected\""));
        assert!(json.contains("\"plan\":\"dev\""));
    }
}
