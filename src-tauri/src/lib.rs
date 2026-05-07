use imap::types::Fetch;
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct EmailHeader {
    pub uid: u32,
    pub subject: String,
    pub from: String,
    pub date: String,
}

#[derive(Debug, Serialize)]
pub struct InboxPage {
    pub headers: Vec<EmailHeader>,
    pub total: usize,
}

#[tauri::command]
fn fetch_inbox(
    email: String,
    password: String,
    page: usize,
    per_page: usize,
) -> Result<InboxPage, String> {
    let client = imap::ClientBuilder::new("imap.gmail.com", 993)
        .connect()
        .map_err(|e| format!("Connection error: {e}"))?;

    let mut session = client
        .login(&email, &password)
        .map_err(|(e, _)| format!("Login error: {e}"))?;

    session
        .select("INBOX")
        .map_err(|e| format!("Select error: {e}"))?;

    let sequence_set = session
        .search("ALL")
        .map_err(|e| format!("Search error: {e}"))?;

    let mut all: Vec<u32> = sequence_set.into_iter().collect();
    all.sort_unstable();
    all.reverse();

    let all: Vec<u32> = all.into_iter().take(150).collect();
    let total = all.len();

    let page = page.max(1);
    let per_page = per_page.max(1);
    let start = (page - 1) * per_page;
    let page_ids: Vec<u32> = all.into_iter().skip(start).take(per_page).collect();

    if page_ids.is_empty() {
        let _ = session.logout();
        return Ok(InboxPage { headers: vec![], total });
    }

    let seq_str = page_ids
        .iter()
        .map(|n| n.to_string())
        .collect::<Vec<_>>()
        .join(",");

    let messages = session
        .fetch(&seq_str, "RFC822.HEADER")
        .map_err(|e| format!("Fetch error: {e}"))?;

    let mut headers: Vec<EmailHeader> = messages
        .iter()
        .filter_map(|msg| parse_header(msg))
        .collect();

    let _ = session.logout();

    headers.sort_by(|a, b| b.uid.cmp(&a.uid));

    Ok(InboxPage { headers, total })
}

fn parse_header(msg: &Fetch) -> Option<EmailHeader> {
    let raw = msg.header()?;
    let text = std::str::from_utf8(raw).ok()?;

    let subject = extract_header(text, "subject").unwrap_or_else(|| "(no subject)".to_string());
    let from = extract_header(text, "from").unwrap_or_else(|| "(unknown)".to_string());
    let date = extract_header(text, "date").unwrap_or_else(|| "(unknown)".to_string());

    Some(EmailHeader {
        uid: msg.message,
        subject,
        from,
        date,
    })
}

fn extract_header(text: &str, field: &str) -> Option<String> {
    let target = format!("{}:", field.to_lowercase());
    let mut result = String::new();
    let mut capturing = false;

    for line in text.lines() {
        let line_lower = line.to_lowercase();

        if capturing {
            if line.starts_with(' ') || line.starts_with('\t') {
                result.push(' ');
                result.push_str(line.trim());
            } else {
                break;
            }
        } else if line_lower.starts_with(&target) {
            let value = &line[target.len()..];
            result.push_str(value.trim());
            capturing = true;
        }
    }

    if result.is_empty() {
        None
    } else {
        Some(result)
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![fetch_inbox])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}