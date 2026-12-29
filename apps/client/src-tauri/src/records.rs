use crate::contract::{Code, CompleteDraft, Record, Summary};
use rusqlite::{params, Connection, OptionalExtension, TransactionBehavior};

pub fn get(db: &Connection, id: &str) -> Result<Option<Record>, Code> {
    db.query_row(
        "SELECT id, record_date, created_at, body FROM records WHERE id = ?1",
        [id],
        |row| {
            Ok(Record {
                record_id: row.get(0)?,
                record_date: row.get(1)?,
                created_at: row.get(2)?,
                body: row.get(3)?,
                file_ids: Vec::new(),
            })
        },
    )
    .optional()
    .map_err(|_| Code::RecordReadFailed)
}

pub fn list(db: &Connection) -> Result<Vec<Summary>, Code> {
    let mut stmt = db
        .prepare("SELECT id, record_date, created_at, body FROM records")
        .map_err(|_| Code::RecordReadFailed)?;
    let rows = stmt
        .query_map([], |row| {
            let body: String = row.get(3)?;
            Ok(Summary {
                record_id: row.get(0)?,
                record_date: row.get(1)?,
                created_at: row.get(2)?,
                preview: body
                    .split(['\r', '\n'])
                    .next()
                    .unwrap_or_default()
                    .to_owned(),
            })
        })
        .map_err(|_| Code::RecordReadFailed)?;
    rows.collect::<rusqlite::Result<_>>()
        .map_err(|_| Code::RecordReadFailed)
}

/// 동일 ID의 완료본은 바꾸지 않는다. 커밋을 마친 연결에서 같은 ID를 읽어야 성공이다.
pub fn save(db: &mut Connection, draft: &CompleteDraft) -> Result<(), Code> {
    let tx = db
        .transaction_with_behavior(TransactionBehavior::Immediate)
        .map_err(|_| Code::RecordWriteFailed)?;
    let inserted = tx
        .execute(
            "INSERT INTO records(id, record_date, created_at, body) VALUES (?1, ?2, ?3, ?4)
         ON CONFLICT(id) DO NOTHING",
            params![
                draft.record_id,
                draft.record_date,
                draft.created_at,
                draft.body
            ],
        )
        .map_err(|_| Code::RecordWriteFailed)?;

    let committed = tx.commit().is_ok();
    if !db.is_autocommit() {
        return Err(Code::SaveOutcomeUnknown);
    }
    let stored = get(db, &draft.record_id).map_err(|_| Code::SaveOutcomeUnknown)?;
    match stored {
        Some(record) if committed && draft.matches(&record) => Ok(()),
        Some(_) if committed && inserted == 0 => Err(Code::InvalidRecord),
        None if !committed => Err(Code::RecordWriteFailed),
        _ => Err(Code::SaveOutcomeUnknown),
    }
}
