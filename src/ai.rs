//! AI engines: one small blocking HTTP client per provider, run on a background thread.
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::mpsc::{channel, Receiver};
use std::time::Duration;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum Provider {
    #[default]
    Anthropic,
    OpenAI,
    Gemini,
    Perplexity,
    Custom,
}

impl Provider {
    pub const ALL: [Provider; 5] = [Provider::Anthropic, Provider::OpenAI, Provider::Gemini, Provider::Perplexity, Provider::Custom];

    pub fn label(self) -> &'static str {
        match self {
            Provider::Anthropic => "Claude (Anthropic)",
            Provider::OpenAI => "ChatGPT (OpenAI)",
            Provider::Gemini => "Gemini (Google)",
            Provider::Perplexity => "Perplexity",
            Provider::Custom => "Eigener Server / lokal",
        }
    }
    pub fn short(self) -> &'static str {
        match self {
            Provider::Anthropic => "Claude",
            Provider::OpenAI => "ChatGPT",
            Provider::Gemini => "Gemini",
            Provider::Perplexity => "Perplexity",
            Provider::Custom => "Eigener Server",
        }
    }
    pub fn blurb(self) -> &'static str {
        match self {
            Provider::Anthropic => "Sehr gründlich bei Recherche mit Websuche und beim Schreiben. Empfohlen.",
            Provider::OpenAI => "Websuche über die Responses-Schnittstelle. Gut für Recherche und Texte.",
            Provider::Gemini => "Websuche über Google. Günstig, schnell.",
            Provider::Perplexity => "Suchmaschine mit AI, liefert Quellen immer mit.",
            Provider::Custom => "OpenRouter, Ollama, LM Studio, Azure oder andere OpenAI-kompatible Server. Ohne Websuche: nur für Texte geeignet.",
        }
    }
    pub fn default_model(self) -> &'static str {
        match self {
            Provider::Anthropic => "claude-sonnet-5-5",
            Provider::OpenAI => "gpt-5",
            Provider::Gemini => "gemini-2.5-pro",
            Provider::Perplexity => "sonar-pro",
            Provider::Custom => "llama3.1",
        }
    }
    pub fn suggested_models(self) -> &'static [&'static str] {
        match self {
            Provider::Anthropic => &["claude-sonnet-5-5", "claude-opus-5-5", "claude-haiku-5-5", "claude-fable-5-2"],
            Provider::OpenAI => &["gpt-5", "gpt-5-mini"],
            Provider::Gemini => &["gemini-2.5-pro", "gemini-2.5-flash"],
            Provider::Perplexity => &["sonar-pro", "sonar", "sonar-reasoning-pro", "sonar-deep-research"],
            Provider::Custom => &[],
        }
    }
    pub fn env_var(self) -> &'static str {
        match self {
            Provider::Anthropic => "ANTHROPIC_API_KEY",
            Provider::OpenAI => "OPENAI_API_KEY",
            Provider::Gemini => "GEMINI_API_KEY",
            Provider::Perplexity => "PERPLEXITY_API_KEY",
            Provider::Custom => "CUSTOM_AI_API_KEY",
        }
    }
    pub fn key_url(self) -> &'static str {
        match self {
            Provider::Anthropic => "https://console.anthropic.com/settings/keys",
            Provider::OpenAI => "https://platform.openai.com/api-keys",
            Provider::Gemini => "https://aistudio.google.com/apikey",
            Provider::Perplexity => "https://www.perplexity.ai/settings/api",
            Provider::Custom => "",
        }
    }
    pub fn web_search(self) -> bool {
        !matches!(self, Provider::Custom)
    }
    pub fn key_required(self) -> bool {
        !matches!(self, Provider::Custom)
    }
    pub fn id(self) -> &'static str {
        match self {
            Provider::Anthropic => "anthropic",
            Provider::OpenAI => "openai",
            Provider::Gemini => "gemini",
            Provider::Perplexity => "perplexity",
            Provider::Custom => "custom",
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct EngineSettings {
    pub provider: Provider,
    pub model: String,
    pub base_url: String,
}

impl EngineSettings {
    pub fn default_for(p: Provider) -> Self {
        Self {
            provider: p,
            model: p.default_model().into(),
            base_url: if p == Provider::Custom { "http://localhost:11434/v1".into() } else { String::new() },
        }
    }
}

// ---------------- keys (kept outside the database file) ----------------

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Keys(pub HashMap<String, String>);

impl Keys {
    fn path() -> std::path::PathBuf {
        crate::model::data_dir().join("schluessel.json")
    }
    pub fn load() -> Self {
        std::fs::read_to_string(Self::path()).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
    }
    pub fn save(&self) -> Result<(), String> {
        let dir = crate::model::data_dir();
        std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        let path = Self::path();
        std::fs::write(&path, serde_json::to_string_pretty(self).unwrap_or_default()).map_err(|e| e.to_string())?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600));
        }
        Ok(())
    }
    /// Stored key, else the provider's environment variable.
    pub fn get(&self, p: Provider) -> String {
        if let Some(k) = self.0.get(p.id()).filter(|k| !k.trim().is_empty()) {
            return k.trim().to_string();
        }
        let mut v = std::env::var(p.env_var()).unwrap_or_default();
        if v.is_empty() && p == Provider::Gemini {
            v = std::env::var("GOOGLE_API_KEY").unwrap_or_default();
        }
        v
    }
    pub fn from_env(&self, p: Provider) -> bool {
        self.0.get(p.id()).is_none_or(|k| k.trim().is_empty()) && !self.get(p).is_empty()
    }
}

// ---------------- requests ----------------

#[derive(Clone, Debug)]
pub struct AiRequest {
    pub engine: EngineSettings,
    pub key: String,
    pub system: String,
    pub prompt: String,
    pub web: bool,
    pub max_tokens: u32,
}

#[derive(Clone, Debug, Default)]
pub struct AiResult {
    pub text: String,
    pub tokens: u64,
    pub searches: u64,
}

fn agent(timeout_s: u64) -> ureq::Agent {
    ureq::Agent::config_builder()
        .http_status_as_error(false)
        .timeout_global(Some(Duration::from_secs(timeout_s)))
        .build()
        .into()
}

fn post(url: &str, headers: &[(&str, String)], body: &Value, timeout_s: u64) -> Result<Value, String> {
    let mut req = agent(timeout_s).post(url).header("content-type", "application/json");
    for (k, v) in headers {
        req = req.header(*k, v.as_str());
    }
    let mut resp = req.send(body.to_string()).map_err(|e| friendly_net_error(&e.to_string()))?;
    let status = resp.status().as_u16();
    let text = resp.body_mut().read_to_string().map_err(|e| e.to_string())?;
    let v: Value = serde_json::from_str(&text).unwrap_or_else(|_| json!({ "raw": text }));
    if status >= 400 {
        return Err(friendly_http_error(status, &v));
    }
    Ok(v)
}

fn get(url: &str, headers: &[(&str, String)]) -> Result<Value, String> {
    let mut req = agent(30).get(url);
    for (k, v) in headers {
        req = req.header(*k, v.as_str());
    }
    let mut resp = req.call().map_err(|e| friendly_net_error(&e.to_string()))?;
    let status = resp.status().as_u16();
    let text = resp.body_mut().read_to_string().map_err(|e| e.to_string())?;
    let v: Value = serde_json::from_str(&text).unwrap_or_else(|_| json!({ "raw": text }));
    if status >= 400 {
        return Err(friendly_http_error(status, &v));
    }
    Ok(v)
}

fn friendly_net_error(e: &str) -> String {
    if e.to_lowercase().contains("timeout") || e.to_lowercase().contains("timed out") {
        "Die Engine hat zu lange gebraucht. Versuche es mit weniger Organisationen pro Durchlauf.".into()
    } else {
        format!("Keine Verbindung zur Engine ({e}). Prüfe Internet und Adresse.")
    }
}

fn friendly_http_error(status: u16, v: &Value) -> String {
    let msg = v
        .pointer("/error/message")
        .or_else(|| v.pointer("/error"))
        .or_else(|| v.pointer("/message"))
        .or_else(|| v.pointer("/raw"))
        .map(|m| m.as_str().map(|s| s.to_string()).unwrap_or_else(|| m.to_string()))
        .unwrap_or_default();
    let msg: String = msg.chars().take(300).collect();
    let hint = match status {
        401 | 403 => "Der Schlüssel wird abgelehnt. Prüfe ihn unter Einstellungen → AI-Engines.",
        404 => "Modell oder Adresse nicht gefunden. Wähle unter Einstellungen ein anderes Modell.",
        429 => "Zu viele Anfragen oder Guthaben aufgebraucht. Kurz warten oder Guthaben prüfen.",
        500..=599 => "Die Engine hat gerade ein Problem. Später erneut versuchen.",
        _ => "Die Engine hat die Anfrage abgelehnt.",
    };
    format!("{hint} (Fehler {status}: {msg})")
}

fn u(v: &Value, p: &str) -> u64 {
    v.pointer(p).and_then(|x| x.as_u64()).unwrap_or(0)
}

pub fn run(req: &AiRequest) -> Result<AiResult, String> {
    let e = &req.engine;
    let model = if e.model.trim().is_empty() { e.provider.default_model().to_string() } else { e.model.trim().to_string() };
    if e.provider.key_required() && req.key.is_empty() {
        return Err(format!("Für {} fehlt der Schlüssel. Trage ihn unter Einstellungen → AI-Engines ein.", e.provider.short()));
    }
    match e.provider {
        Provider::Anthropic => {
            let mut messages = vec![json!({"role": "user", "content": req.prompt})];
            let mut out = AiResult::default();
            for _ in 0..4 {
                let mut body = json!({
                    "model": model,
                    "max_tokens": req.max_tokens,
                    "messages": messages,
                });
                if !req.system.is_empty() {
                    body["system"] = json!(req.system);
                }
                if req.web {
                    body["tools"] = json!([{ "type": "web_search_20250305", "name": "web_search", "max_uses": 25 }]);
                }
                let v = post(
                    "https://api.anthropic.com/v1/messages",
                    &[("x-api-key", req.key.clone()), ("anthropic-version", "2023-06-01".into())],
                    &body,
                    600,
                )?;
                out.tokens += u(&v, "/usage/input_tokens") + u(&v, "/usage/output_tokens");
                out.searches += u(&v, "/usage/server_tool_use/web_search_requests");
                let content = v.get("content").cloned().unwrap_or(json!([]));
                for b in content.as_array().into_iter().flatten() {
                    if b.get("type").and_then(|t| t.as_str()) == Some("text") {
                        out.text.push_str(b.get("text").and_then(|t| t.as_str()).unwrap_or(""));
                    }
                }
                if v.get("stop_reason").and_then(|s| s.as_str()) == Some("pause_turn") {
                    messages.push(json!({"role": "assistant", "content": content}));
                    out.text.clear();
                    continue;
                }
                break;
            }
            Ok(out)
        }
        Provider::OpenAI => {
            let mut body = json!({ "model": model, "input": req.prompt });
            if !req.system.is_empty() {
                body["instructions"] = json!(req.system);
            }
            if req.web {
                body["tools"] = json!([{ "type": "web_search" }]);
            }
            let base = if e.base_url.trim().is_empty() { "https://api.openai.com/v1".to_string() } else { e.base_url.trim().trim_end_matches('/').to_string() };
            let v = post(&format!("{base}/responses"), &[("authorization", format!("Bearer {}", req.key))], &body, 600)?;
            let mut out = AiResult { tokens: u(&v, "/usage/total_tokens"), ..Default::default() };
            for item in v.get("output").and_then(|o| o.as_array()).into_iter().flatten() {
                match item.get("type").and_then(|t| t.as_str()) {
                    Some("web_search_call") => out.searches += 1,
                    Some("message") => {
                        for c in item.get("content").and_then(|c| c.as_array()).into_iter().flatten() {
                            if let Some(t) = c.get("text").and_then(|t| t.as_str()) {
                                out.text.push_str(t);
                            }
                        }
                    }
                    _ => {}
                }
            }
            Ok(out)
        }
        Provider::Gemini => {
            let mut body = json!({ "contents": [{ "role": "user", "parts": [{ "text": req.prompt }] }] });
            if !req.system.is_empty() {
                body["systemInstruction"] = json!({ "parts": [{ "text": req.system }] });
            }
            if req.web {
                body["tools"] = json!([{ "google_search": {} }]);
            }
            let url = format!("https://generativelanguage.googleapis.com/v1beta/models/{model}:generateContent");
            let v = post(&url, &[("x-goog-api-key", req.key.clone())], &body, 600)?;
            let mut out = AiResult { tokens: u(&v, "/usageMetadata/totalTokenCount"), ..Default::default() };
            for p in v.pointer("/candidates/0/content/parts").and_then(|p| p.as_array()).into_iter().flatten() {
                if let Some(t) = p.get("text").and_then(|t| t.as_str()) {
                    out.text.push_str(t);
                }
            }
            out.searches = v.pointer("/candidates/0/groundingMetadata/webSearchQueries").and_then(|q| q.as_array()).map(|a| a.len() as u64).unwrap_or(0);
            Ok(out)
        }
        Provider::Perplexity | Provider::Custom => {
            let base = if e.provider == Provider::Perplexity {
                "https://api.perplexity.ai".to_string()
            } else {
                e.base_url.trim().trim_end_matches('/').to_string()
            };
            let mut messages = vec![];
            if !req.system.is_empty() {
                messages.push(json!({"role": "system", "content": req.system}));
            }
            messages.push(json!({"role": "user", "content": req.prompt}));
            let body = json!({ "model": model, "messages": messages, "max_tokens": req.max_tokens });
            let mut headers = vec![];
            if !req.key.is_empty() {
                headers.push(("authorization", format!("Bearer {}", req.key)));
            }
            let v = post(&format!("{base}/chat/completions"), &headers, &body, 600)?;
            let mut text = v.pointer("/choices/0/message/content").and_then(|t| t.as_str()).unwrap_or("").to_string();
            // Perplexity returns its sources separately; append them so the user can follow up.
            if let Some(c) = v.get("citations").and_then(|c| c.as_array()) {
                if !c.is_empty() && !text.contains("```") {
                    text.push_str("\n\nQuellen:\n");
                    for (i, u) in c.iter().enumerate() {
                        text.push_str(&format!("[{}] {}\n", i + 1, u.as_str().unwrap_or("")));
                    }
                }
            }
            Ok(AiResult { text, tokens: u(&v, "/usage/total_tokens"), searches: 0 })
        }
    }
}

pub fn list_models(e: &EngineSettings, key: &str) -> Result<Vec<String>, String> {
    let mut names = match e.provider {
        Provider::Anthropic => {
            let v = get("https://api.anthropic.com/v1/models?limit=100", &[("x-api-key", key.to_string()), ("anthropic-version", "2023-06-01".into())])?;
            v.get("data").and_then(|d| d.as_array()).into_iter().flatten().filter_map(|m| m.get("id")?.as_str().map(String::from)).collect::<Vec<_>>()
        }
        Provider::OpenAI | Provider::Custom => {
            let base = if e.provider == Provider::OpenAI && e.base_url.trim().is_empty() { "https://api.openai.com/v1".to_string() } else { e.base_url.trim().trim_end_matches('/').to_string() };
            let headers = if key.is_empty() { vec![] } else { vec![("authorization", format!("Bearer {key}"))] };
            let v = get(&format!("{base}/models"), &headers)?;
            v.get("data").and_then(|d| d.as_array()).into_iter().flatten().filter_map(|m| m.get("id")?.as_str().map(String::from)).collect()
        }
        Provider::Gemini => {
            let v = get("https://generativelanguage.googleapis.com/v1beta/models?pageSize=200", &[("x-goog-api-key", key.to_string())])?;
            v.get("models")
                .and_then(|d| d.as_array())
                .into_iter()
                .flatten()
                .filter(|m| m.get("supportedGenerationMethods").map(|s| s.to_string().contains("generateContent")).unwrap_or(true))
                .filter_map(|m| m.get("name")?.as_str().map(|s| s.trim_start_matches("models/").to_string()))
                .collect()
        }
        Provider::Perplexity => e.provider.suggested_models().iter().map(|s| s.to_string()).collect(),
    };
    if e.provider == Provider::OpenAI {
        names.retain(|n| n.starts_with("gpt") || n.starts_with('o'));
    }
    names.sort();
    names.dedup();
    Ok(names)
}

/// Run a closure on a background thread; the receiver gets exactly one message.
pub fn spawn<T: Send + 'static>(f: impl FnOnce() -> T + Send + 'static) -> Receiver<T> {
    let (tx, rx) = channel();
    std::thread::spawn(move || {
        let _ = tx.send(f());
    });
    rx
}

// ---------------- parsing answers ----------------

/// Find the CSV part of a model answer (inside a code block or starting at the header line).
pub fn extract_csv(text: &str) -> String {
    let mut best = String::new();
    let mut in_block = false;
    let mut block = String::new();
    for line in text.lines() {
        let t = line.trim_start();
        if t.starts_with("```") {
            if in_block {
                if block.to_lowercase().contains("organisation") && block.len() > best.len() {
                    best = block.clone();
                }
                block.clear();
            }
            in_block = !in_block;
            continue;
        }
        if in_block {
            block.push_str(line);
            block.push('\n');
        }
    }
    if in_block && block.to_lowercase().contains("organisation") && block.len() > best.len() {
        best = block;
    }
    if !best.is_empty() {
        return best;
    }
    // no code block: take from the header line on, while lines look like CSV
    let lines: Vec<&str> = text.lines().collect();
    if let Some(start) = lines.iter().position(|l| l.to_lowercase().starts_with("organisation")) {
        let sep_count = lines[start].matches(';').count().max(1);
        return lines[start..]
            .iter()
            .take_while(|l| l.trim().is_empty() || l.matches(';').count() >= sep_count.div_ceil(2))
            .filter(|l| !l.trim().is_empty())
            .map(|l| format!("{l}\n"))
            .collect();
    }
    String::new()
}

pub fn extract_json(text: &str) -> Option<Value> {
    let start = text.find('{')?;
    let end = text.rfind('}')?;
    if end <= start {
        return None;
    }
    serde_json::from_str(&text[start..=end]).ok()
}

pub fn js(v: &Value, k: &str) -> String {
    match v.get(k) {
        Some(Value::String(s)) => s.trim().to_string(),
        Some(Value::Number(n)) => n.to_string(),
        Some(Value::Array(a)) => a.iter().filter_map(|x| x.as_str()).collect::<Vec<_>>().join(", "),
        _ => String::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn csv_extraction() {
        let t = "Hier die Ergebnisse:\n```csv\norganisation;ort\nA;B\n```\nFertig.";
        assert_eq!(extract_csv(t), "organisation;ort\nA;B\n");
        let t2 = "organisation;ort;land\nA;B;C\nX;Y;Z\n\nHinweis: alles geprüft";
        assert!(extract_csv(t2).contains("X;Y;Z"));
        assert!(!extract_csv(t2).contains("Hinweis"));
        let j = extract_json("Antwort: {\"status\": \"bestaetigt\"} ok").unwrap();
        assert_eq!(js(&j, "status"), "bestaetigt");
    }
}
