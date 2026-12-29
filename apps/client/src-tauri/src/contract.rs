use chrono::{DateTime, Local, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use uuid::{Uuid, Variant, Version};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Code {
    VaultFilesMissing,
    KeyMissing,
    VaultAccessDenied,
    KeyAccessDenied,
    KeyStoreUnavailable,
    VaultDecryptFailed,
    VaultIncomplete,
    VaultIoFailed,
    SchemaUnsupported,
    MigrationFailed,
    VaultNotReady,
    InvalidRecord,
    RecordWriteFailed,
    RecordReadFailed,
    SaveOutcomeUnknown,
}

#[derive(Serialize)]
#[serde(
    tag = "status",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum Reply {
    Ready {
        vault_id: &'static str,
        content_state: ContentState,
    },
    Saved {
        record_id: String,
    },
    Listed {
        records: Vec<Summary>,
    },
    Found {
        record: Record,
    },
    NotFound,
    Error {
        code: Code,
    },
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub enum ContentState {
    Empty,
    HasRecords,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CompleteDraft {
    operation: String,
    pub record_id: String,
    pub record_date: String,
    pub created_at: String,
    pub body: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Record {
    pub record_id: String,
    pub record_date: String,
    pub created_at: String,
    pub body: String,
    pub file_ids: Vec<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Summary {
    pub record_id: String,
    pub record_date: String,
    pub created_at: String,
    pub preview: String,
}

pub fn valid_id(id: &str) -> bool {
    Uuid::parse_str(id).is_ok_and(|uuid| {
        uuid.get_variant() == Variant::RFC4122
            && uuid.get_version() == Some(Version::Random)
            && uuid.to_string() == id
    })
}

// RFC 3339 파서는 오프셋과 임의 소수 정밀도도 허용하므로 계약 형식과 대조한다.
fn instant(value: &str) -> Option<DateTime<Utc>> {
    let format = match value.len() {
        20 => "%Y-%m-%dT%H:%M:%SZ",
        24 => "%Y-%m-%dT%H:%M:%S%.3fZ",
        _ => return None,
    };
    let utc = DateTime::parse_from_rfc3339(value).ok()?.to_utc();
    (utc.format(format).to_string() == value && utc.timestamp_subsec_nanos() < 1_000_000_000)
        .then_some(utc)
}

impl CompleteDraft {
    pub fn validate(&self) -> Result<(), Code> {
        let date = NaiveDate::parse_from_str(&self.record_date, "%Y-%m-%d")
            .map_err(|_| Code::InvalidRecord)?;
        if self.operation != "completeDraft"
            || !valid_id(&self.record_id)
            || self.record_date.len() != 10
            || date.to_string() != self.record_date
            || date > Local::now().date_naive()
            || instant(&self.created_at).is_none()
            || self.body.trim().is_empty()
        {
            return Err(Code::InvalidRecord);
        }
        Ok(())
    }

    pub fn matches(&self, stored: &Record) -> bool {
        self.record_id == stored.record_id
            && self.body == stored.body
            && self.record_date == stored.record_date
            && instant(&self.created_at) == instant(&stored.created_at)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{json, Value};

    fn request() -> Value {
        json!({
            "operation":"completeDraft",
            "recordId":"d9ed85fb-9307-4a2f-bd64-407850ade97a",
            "recordDate":"2024-02-29",
            "createdAt":"2024-03-01T10:30:00.120Z",
            "body":"\n 한글 & < > "
        })
    }

    #[test]
    fn validates_calendar_date_and_utc_precision_without_rewriting() {
        for created in ["2024-03-01T10:30:00Z", "2024-03-01T10:30:00.120Z"] {
            let mut value = request();
            value["createdAt"] = json!(created);
            let draft: CompleteDraft = serde_json::from_value(value).unwrap();
            assert_eq!(draft.validate(), Ok(()));
            assert_eq!(draft.created_at, created);
            assert_eq!(draft.record_date, "2024-02-29");
        }
    }

    #[test]
    fn rejects_invalid_draft_fields() {
        let tomorrow = Local::now().date_naive().succ_opt().unwrap().to_string();
        for (key, invalid) in [
            ("operation", "updateRecord"),
            ("recordId", "bad"),
            ("recordId", "d9ed85fb-9307-1a2f-bd64-407850ade97a"),
            ("recordId", "d9ed85fb-9307-4a2f-1d64-407850ade97a"),
            ("recordId", "D9ED85FB-9307-4A2F-BD64-407850ADE97A"),
            ("recordId", "d9ed85fb93074a2fbd64407850ade97a"),
            ("recordDate", "2023-02-29"),
            ("recordDate", "2024-2-01"),
            ("recordDate", "-0001-12-12"),
            ("recordDate", &tomorrow),
            ("createdAt", "2024-03-01T10:30:00.1Z"),
            ("createdAt", "2024-03-01T10:30:00.0000Z"),
            ("createdAt", "2024-03-01T10:30:00+00:00"),
            ("createdAt", "2024-03-01T24:30:00Z"),
            ("createdAt", "2024-02-30T10:30:00Z"),
            ("body", ""),
            ("body", " \t\r\n"),
        ] {
            let mut value = request();
            value[key] = json!(invalid);
            let draft: CompleteDraft = serde_json::from_value(value).unwrap();
            assert_eq!(draft.validate(), Err(Code::InvalidRecord), "{key}");
        }
    }
}
