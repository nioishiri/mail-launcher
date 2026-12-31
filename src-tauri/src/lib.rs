mod auth;
mod cache;
mod commands;
mod error;
mod gmail;
mod header;
mod mime;
mod models;
mod provider;
mod state;
mod sync;

use std::sync::Arc;
use std::time::Duration;

use tauri::Manager;

use crate::auth::{CredentialManagerStore, TokenManager};
use crate::cache::Cache;
use crate::gmail::GmailProvider;
use crate::provider::MailProvider;
use crate::state::AppState;

pub fn run() {
    dotenvy::dotenv().ok();

    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_notification::init())
        .setup(|app| {
            let data_dir = app.path().app_data_dir()?;
            let cache = Arc::new(Cache::open(&data_dir.join("cache.db"))?);
            let http = reqwest::Client::builder()
                .user_agent(format!("MailLauncher/{}", env!("CARGO_PKG_VERSION")))
                .connect_timeout(Duration::from_secs(15))
                .timeout(Duration::from_secs(45))
                .build()?;
            let tokens = Arc::new(TokenManager::new(
                Arc::new(CredentialManagerStore),
                http.clone(),
            ));
            let provider: Arc<dyn MailProvider> =
                Arc::new(GmailProvider::new(http.clone(), tokens.clone()));
            app.manage(AppState {
                cache,
                tokens,
                provider,
                http,
                login_lock: tokio::sync::Mutex::new(()),
                sync_lock: tokio::sync::Mutex::new(()),
            });

            let handle = app.handle().clone();
            tauri::async_runtime::spawn(async move {
                sync::poll_loop(handle).await;
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::bootstrap,
            commands::start_login,
            commands::logout,
            commands::list_labels,
            commands::list_messages,
            commands::get_message,
            commands::send_message,
            commands::modify_message,
            commands::trash_message,
            commands::save_attachment,
            commands::sync_now,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
