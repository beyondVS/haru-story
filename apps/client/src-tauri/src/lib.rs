mod contract;
mod keys;
mod records;
mod vault;

use contract::{Code, CompleteDraft, Reply};
use serde::Deserialize;
use tauri::{
    ipc::{InvokeBody, Request},
    Manager, Runtime, State,
};
use vault::Vault;

// Tauri 기본 인자 오류로 입력값이 노출되거나 Promise가 거절되지 않도록 여기서 역직렬화한다.
fn decode<'a, T: Deserialize<'a>>(input: &'a Request<'_>) -> Result<T, Code> {
    let InvokeBody::Json(value) = input.body() else {
        return Err(Code::InvalidRecord);
    };
    T::deserialize(value).map_err(|_| Code::InvalidRecord)
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SaveArgs {
    request: CompleteDraft,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct GetArgs {
    record_id: String,
}

#[tauri::command(async)]
fn initialize_vault<R: Runtime>(app: tauri::AppHandle<R>, vault: State<'_, Vault>) -> Reply {
    vault
        .initialize(|| {
            app.path()
                .app_local_data_dir()
                .map_err(|_| Code::VaultIoFailed)
        })
        .unwrap_or_else(|code| Reply::Error { code })
}

#[tauri::command(async)]
fn save_record(vault: State<'_, Vault>, input: Request<'_>) -> Reply {
    vault.with_db(|db| {
        let SaveArgs { request } = decode(&input)?;
        request.validate()?;
        records::save(db, &request)?;
        Ok(Reply::Saved {
            record_id: request.record_id,
        })
    })
}

#[tauri::command(async)]
fn list_records(vault: State<'_, Vault>) -> Reply {
    vault.with_db(|db| {
        Ok(Reply::Listed {
            records: records::list(db)?,
        })
    })
}

#[tauri::command(async)]
fn get_record(vault: State<'_, Vault>, input: Request<'_>) -> Reply {
    vault.with_db(|db| {
        let GetArgs { record_id } = decode(&input)?;
        if !contract::valid_id(&record_id) {
            return Err(Code::InvalidRecord);
        }
        Ok(match records::get(db, &record_id)? {
            Some(record) => Reply::Found { record },
            None => Reply::NotFound,
        })
    })
}

fn commands<R: Runtime>(builder: tauri::Builder<R>) -> tauri::Builder<R> {
    builder.invoke_handler(tauri::generate_handler![
        initialize_vault,
        save_record,
        list_records,
        get_record
    ])
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    commands(tauri::Builder::default())
        .setup(|app| {
            app.manage(Vault::new(keys::SystemKeys(
                app.config().identifier.clone(),
            )));
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("failed to run Haru Story");
}

#[cfg(test)]
mod tests;
