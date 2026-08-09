use serde::{Deserialize, Serialize};
use std::cell::RefCell;
use std::sync::atomic::{AtomicU32, Ordering};
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
#[derive(Clone, Serialize, Deserialize)]
pub enum WorkspaceType {
    Personal,
    Freelance,
    Business,
}

#[wasm_bindgen(getter_with_clone)]
#[derive(Clone, Serialize, Deserialize)]
pub struct Entry {
    pub account_id: String,
    pub amount: i64,
}

#[wasm_bindgen(getter_with_clone)]
#[derive(Clone, Serialize, Deserialize)]
pub struct Account {
    pub id: String,
    pub name: String,
    pub account_type: String,
}

#[wasm_bindgen(getter_with_clone)]
#[derive(Clone, Serialize, Deserialize)]
pub struct Transaction {
    pub id: String,
    pub date: String,
    pub description: String,
    pub entries: Vec<Entry>,
}

impl Transaction {
    pub fn is_valid(&self) -> bool {
        self.entries.iter().map(|e| e.amount).sum::<i64>() == 0
    }
}

#[wasm_bindgen(getter_with_clone)]
#[derive(Clone, Serialize, Deserialize)]
pub struct Ledger {
    pub accounts: Vec<Account>,
    pub transactions: Vec<Transaction>,
}

#[wasm_bindgen(getter_with_clone)]
#[derive(Clone, Serialize, Deserialize)]
pub struct Workspace {
    pub id: String,
    pub name: String,
    pub workspace_type: WorkspaceType,
    pub ledger: Ledger,
}

#[wasm_bindgen]
impl Workspace {
    #[wasm_bindgen(constructor)]
    pub fn new(id: String, name: String, workspace_type: WorkspaceType) -> Workspace {
        Workspace {
            id,
            name,
            workspace_type,
            ledger: Ledger {
                accounts: Vec::new(),
                transactions: Vec::new(),
            },
        }
    }
}

thread_local! {
    static ACTIVE_WORKSPACE: RefCell<Option<Workspace>> = RefCell::new(None);
}

static NEXT_ID: AtomicU32 = AtomicU32::new(1);

#[wasm_bindgen]
pub fn init_system() {
    ACTIVE_WORKSPACE.with(|ws| {
        *ws.borrow_mut() = None;
    });
}

fn parse_workspace_type(ws_type: &str) -> Result<WorkspaceType, String> {
    match ws_type {
        "Personal" => Ok(WorkspaceType::Personal),
        "Freelance" => Ok(WorkspaceType::Freelance),
        "Business" => Ok(WorkspaceType::Business),
        other => Err(format!("invalid workspace type: {other}")),
    }
}

fn create_workspace_inner(name: &str, ws_type: &str) -> Result<String, String> {
    let workspace_type = parse_workspace_type(ws_type)?;

    let id = NEXT_ID.fetch_add(1, Ordering::Relaxed).to_string();
    let workspace = Workspace::new(id.clone(), name.to_string(), workspace_type);

    ACTIVE_WORKSPACE.with(|ws| {
        *ws.borrow_mut() = Some(workspace);
    });

    Ok(id)
}

#[wasm_bindgen]
pub fn create_workspace(name: &str, ws_type: &str) -> Result<String, JsValue> {
    create_workspace_inner(name, ws_type).map_err(|e| JsValue::from_str(&e))
}

#[wasm_bindgen]
pub fn get_active_workspace_json() -> Option<String> {
    ACTIVE_WORKSPACE.with(|ws| {
        ws.borrow()
            .as_ref()
            .and_then(|w| serde_json::to_string(w).ok())
    })
}

fn add_transaction_inner(transaction_json: &str) -> Result<(), String> {
    let transaction: Transaction = serde_json::from_str(transaction_json)
        .map_err(|e| format!("failed to parse transaction JSON: {e}"))?;

    if !transaction.is_valid() {
        return Err("transaction entries do not sum to zero: invalid double-entry".to_string());
    }

    ACTIVE_WORKSPACE.with(|ws| {
        let mut guard = ws.borrow_mut();
        let workspace = guard
            .as_mut()
            .ok_or_else(|| "no active workspace: create one first".to_string())?;

        workspace.ledger.transactions.push(transaction);
        Ok(())
    })
}

#[wasm_bindgen]
pub fn validate_and_add_transaction(transaction_json: &str) -> Result<(), JsValue> {
    add_transaction_inner(transaction_json).map_err(|e| JsValue::from_str(&e))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_transaction(id: &str, amounts: &[i64]) -> String {
        let entries = amounts
            .iter()
            .map(|a| format!(r#"{{"account_id":"a{}","amount":{a}}}"#, a))
            .collect::<Vec<_>>()
            .join(",");
        format!(
            r#"{{"id":"{id}","date":"2026-08-08","description":"test","entries":[{entries}]}}"#
        )
    }

    #[test]
    fn create_workspace_ok_and_invalid_type_errors() {
        init_system();
        let id = create_workspace("Mi Negocio", "Business").expect("valid type creates");
        assert!(!id.is_empty());

        let err = create_workspace_inner("nope", "Banana").unwrap_err();
        assert_eq!(err, "invalid workspace type: Banana");
    }

    #[test]
    fn double_entry_validation_rejects_nonzero_sum() {
        init_system();
        create_workspace("test", "Personal").unwrap();

        let valid = sample_transaction("t1", &[-5, 5]);
        add_transaction_inner(&valid).expect("zero-sum entries are valid");

        let invalid = sample_transaction("t2", &[-5, 3]);
        let err = add_transaction_inner(&invalid).unwrap_err();
        assert!(err.contains("zero"));
    }

    #[test]
    fn get_active_workspace_json_round_trips() {
        init_system();
        create_workspace("test", "Freelance").unwrap();

        let json = get_active_workspace_json().expect("active workspace exists");
        let ws: Workspace = serde_json::from_str(&json).expect("json parses back");
        assert_eq!(ws.name, "test");
        assert!(matches!(ws.workspace_type, WorkspaceType::Freelance));
        assert!(ws.ledger.transactions.is_empty());

        init_system();
        assert_eq!(get_active_workspace_json(), None);
    }
}
