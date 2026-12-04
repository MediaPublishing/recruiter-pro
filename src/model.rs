use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

// ---------- dates ----------

pub fn today() -> String {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    date_from_days((secs / 86_400) as i64)
}

pub fn date_from_days(z: i64) -> String {
    let z = z + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    format!("{y:04}-{m:02}-{d:02}")
}

pub fn days_from_date(s: &str) -> Option<i64> {
    let mut it = s.trim().split('-');
    let y: i64 = it.next()?.parse().ok()?;
    let m: i64 = it.next()?.parse().ok()?;
    let d: i64 = it.next()?.parse().ok()?;
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let mp = if m > 2 { m - 3 } else { m + 9 };
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    Some(era * 146_097 + doe - 719_468)
}

pub fn add_days(date: &str, n: i64) -> String {
    days_from_date(date).map(|d| date_from_days(d + n)).unwrap_or_else(today)
}

pub fn days_between(a: &str, b: &str) -> Option<i64> {
    Some(days_from_date(b)? - days_from_date(a)?)
}

// ---------- data ----------

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum Check {
    #[default]
    Ungeprueft,
    Bestaetigt,
    Veraltet,
}
impl Check {
    pub fn label(self) -> &'static str {
        match self {
            Check::Ungeprueft => "ungeprüft",
            Check::Bestaetigt => "bestätigt",
            Check::Veraltet => "veraltet",
        }
    }
    pub const ALL: [Check; 3] = [Check::Ungeprueft, Check::Bestaetigt, Check::Veraltet];
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum Salutation {
    #[default]
    FormalTitel,
    Formal,
    Informell,
}
impl Salutation {
    pub fn label(self) -> &'static str {
        match self {
            Salutation::FormalTitel => "formell mit Titel",
            Salutation::Formal => "formell",
            Salutation::Informell => "informell",
        }
    }
    pub const ALL: [Salutation; 3] = [Salutation::FormalTitel, Salutation::Formal, Salutation::Informell];
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Profile {
    pub id: u64,
    pub name: String,
    pub industry: String,
    pub org_type: String,
    pub specialization: String,
    pub roles: String,
    pub country: String,
    pub region: String,
    pub language: String,
    pub salutation: Salutation,
    pub privacy_regime: String,
    pub retention_days: i64,
    pub followup_days: i64,
    pub search_terms: String,
    pub source_types: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Campaign {
    pub id: u64,
    pub name: String,
    pub profile_id: u64,
    pub position: String,
    pub candidate: String,
    pub attachments: Vec<String>,
    pub template_id: u64,
    pub active: bool,
    pub created: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Organization {
    pub id: u64,
    pub name: String,
    pub org_type: String,
    pub department: String,
    pub city: String,
    pub region: String,
    pub country: String,
    pub website: String,
    pub phone: String,
    pub source: String,
    pub check: Check,
    pub verified_on: String,
    pub crm_id: String,
    pub campaign_ids: Vec<u64>,
    pub notes: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Contact {
    pub id: u64,
    pub org_id: u64,
    pub title: String,
    pub first_name: String,
    pub last_name: String,
    pub gender: String, // "f", "m" or ""
    pub role: String,
    pub email: String,
    pub phone: String,
    pub source: String,
    pub check: Check,
    pub verified_on: String,
    pub legal_basis: String,
    pub created: String,
    pub crm_id: String,
}
impl Contact {
    pub fn full_name(&self) -> String {
        let mut s = String::new();
        for p in [&self.title, &self.first_name, &self.last_name] {
            if !p.trim().is_empty() {
                if !s.is_empty() {
                    s.push(' ');
                }
                s.push_str(p.trim());
            }
        }
        if s.is_empty() {
            self.role.clone()
        } else {
            s
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Job {
    pub id: u64,
    pub org_id: u64,
    pub title: String,
    pub url: String,
    pub found_on: String,
    pub source: String,
    pub active: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Template {
    pub id: u64,
    pub name: String,
    pub language: String,
    pub subject: String,
    pub body: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum DraftState {
    #[default]
    Entwurf,
    Freigegeben,
    Exportiert,
    Versendet,
    Verworfen,
}
impl DraftState {
    pub fn label(self) -> &'static str {
        match self {
            DraftState::Entwurf => "Entwurf",
            DraftState::Freigegeben => "freigegeben",
            DraftState::Exportiert => "als Outlook-Entwurf exportiert",
            DraftState::Versendet => "versendet",
            DraftState::Verworfen => "verworfen",
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Draft {
    pub id: u64,
    pub campaign_id: u64,
    pub contact_id: u64,
    pub subject: String,
    pub body: String,
    pub attachments: Vec<String>,
    pub state: DraftState,
    pub created: String,
    pub approved_on: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Activity {
    pub id: u64,
    pub contact_id: u64,
    pub org_id: u64,
    pub campaign_id: u64,
    pub date: String,
    pub kind: String,
    pub note: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct FollowUp {
    pub id: u64,
    pub contact_id: u64,
    pub campaign_id: u64,
    pub due: String,
    pub note: String,
    pub done: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Reply {
    pub id: u64,
    pub received: String,
    pub from: String,
    pub subject: String,
    pub body: String,
    pub contact_id: u64,
    pub outcome: String,
    pub ai_hint: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Settings {
    pub sender_name: String,
    pub sender_company: String,
    pub sender_email: String,
    pub signature: String,
    pub engines: Vec<crate::ai::EngineSettings>,
    pub research_engine: crate::ai::Provider,
    pub writing_engine: crate::ai::Provider,
    pub hide_help: bool,
    pub ai_budget_tokens: u64,
    pub used_tokens: u64,
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Db {
    pub version: u32,
    pub next_id: u64,
    pub profiles: Vec<Profile>,
    pub campaigns: Vec<Campaign>,
    pub orgs: Vec<Organization>,
    pub contacts: Vec<Contact>,
    pub jobs: Vec<Job>,
    pub templates: Vec<Template>,
    pub drafts: Vec<Draft>,
    pub activities: Vec<Activity>,
    pub followups: Vec<FollowUp>,
    pub replies: Vec<Reply>,
    pub blocklist: Vec<String>,
    pub privacy_log: Vec<String>,
    pub ignored_dups: Vec<(u64, u64)>,
    pub settings: Settings,
}

// ---------- helpers ----------

pub fn normalize(s: &str) -> String {
    let lower = s.to_lowercase();
    let mut out = String::new();
    for ch in lower.chars() {
        match ch {
            'ä' => out.push_str("ae"),
            'ö' => out.push_str("oe"),
            'ü' => out.push_str("ue"),
            'ß' => out.push_str("ss"),
            'é' | 'è' | 'ê' => out.push('e'),
            'á' | 'à' | 'â' => out.push('a'),
            c if c.is_alphanumeric() => out.push(c),
            _ => out.push(' '),
        }
    }
    const STOP: [&str; 16] = [
        "gmbh", "ag", "ggmbh", "kg", "co", "mbh", "ev", "e", "v", "sa", "ltd", "inc", "bv", "der", "die", "des",
    ];
    out.split_whitespace()
        .filter(|w| !STOP.contains(w))
        .collect::<Vec<_>>()
        .join(" ")
}

pub fn domain_of(s: &str) -> String {
    let s = s.trim().to_lowercase();
    let s = s.rsplit('@').next().unwrap_or(&s).to_string();
    let s = s
        .trim_start_matches("https://")
        .trim_start_matches("http://")
        .trim_start_matches("www.");
    s.split(['/', '?', '#']).next().unwrap_or("").to_string()
}

pub fn similarity(a: &str, b: &str) -> f32 {
    let ta: Vec<&str> = a.split_whitespace().collect();
    let tb: Vec<&str> = b.split_whitespace().collect();
    if ta.is_empty() || tb.is_empty() {
        return 0.0;
    }
    let inter = ta.iter().filter(|t| tb.contains(t)).count() as f32;
    let union = (ta.len() + tb.len()) as f32 - inter;
    inter / union
}

pub struct DupPair {
    pub a: u64,
    pub b: u64,
    pub score: f32,
    pub reason: String,
}

impl Db {
    pub fn new_id(&mut self) -> u64 {
        self.next_id += 1;
        self.next_id
    }
    pub fn profile(&self, id: u64) -> Option<&Profile> {
        self.profiles.iter().find(|p| p.id == id)
    }
    pub fn campaign(&self, id: u64) -> Option<&Campaign> {
        self.campaigns.iter().find(|p| p.id == id)
    }
    pub fn org(&self, id: u64) -> Option<&Organization> {
        self.orgs.iter().find(|p| p.id == id)
    }
    pub fn contact(&self, id: u64) -> Option<&Contact> {
        self.contacts.iter().find(|p| p.id == id)
    }
    pub fn org_name(&self, id: u64) -> String {
        self.org(id).map(|o| o.name.clone()).unwrap_or_else(|| "?".into())
    }
    pub fn contact_name(&self, id: u64) -> String {
        self.contact(id).map(|c| c.full_name()).unwrap_or_else(|| "(gelöscht)".into())
    }
    pub fn is_blocked(&self, email: &str) -> bool {
        let e = email.trim().to_lowercase();
        !e.is_empty() && self.blocklist.iter().any(|b| b.to_lowercase() == e)
    }

    pub fn find_duplicates(&self) -> Vec<DupPair> {
        let mut out = vec![];
        let n: Vec<(u64, String, String, String)> = self
            .orgs
            .iter()
            .map(|o| (o.id, normalize(&o.name), normalize(&o.city), domain_of(&o.website)))
            .collect();
        for i in 0..n.len() {
            for j in (i + 1)..n.len() {
                let (ia, na, ca, da) = &n[i];
                let (ib, nb, cb, db) = &n[j];
                let mut reasons = vec![];
                let mut score = similarity(na, nb);
                if !da.is_empty() && da == db {
                    score = score.max(0.95);
                    reasons.push(format!("gleiche Domain {da}"));
                }
                if na == nb {
                    score = 1.0;
                    reasons.push("gleicher Name".into());
                }
                let same_city = !ca.is_empty() && ca == cb;
                if same_city {
                    score += 0.1;
                    reasons.push("gleicher Ort".into());
                } else if !ca.is_empty() && !cb.is_empty() && da != db {
                    score -= 0.3;
                }
                if score >= 0.6 && !self.ignored_dups.contains(&(*ia, *ib)) {
                    if reasons.is_empty() || (reasons.len() == 1 && same_city) {
                        reasons.insert(0, format!("ähnlicher Name ({:.0} %)", similarity(na, nb) * 100.0));
                    }
                    out.push(DupPair { a: *ia, b: *ib, score: score.min(1.0), reason: reasons.join(", ") });
                }
            }
        }
        out.sort_by(|a, b| b.score.partial_cmp(&a.score).unwrap());
        out
    }

    /// Merge org `b` into org `a`: move contacts/jobs, fill empty fields, delete b.
    pub fn merge_orgs(&mut self, a: u64, b: u64) {
        let Some(ob) = self.org(b).cloned() else { return };
        if let Some(oa) = self.orgs.iter_mut().find(|o| o.id == a) {
            macro_rules! fill {
                ($f:ident) => {
                    if oa.$f.trim().is_empty() {
                        oa.$f = ob.$f.clone();
                    }
                };
            }
            fill!(department);
            fill!(city);
            fill!(region);
            fill!(country);
            fill!(website);
            fill!(phone);
            fill!(crm_id);
            if !ob.source.is_empty() && !oa.source.contains(&ob.source) {
                oa.source = format!("{} | {}", oa.source, ob.source);
            }
            for c in ob.campaign_ids {
                if !oa.campaign_ids.contains(&c) {
                    oa.campaign_ids.push(c);
                }
            }
        }
        for c in self.contacts.iter_mut().filter(|c| c.org_id == b) {
            c.org_id = a;
        }
        for j in self.jobs.iter_mut().filter(|j| j.org_id == b) {
            j.org_id = a;
        }
        for x in self.activities.iter_mut().filter(|x| x.org_id == b) {
            x.org_id = a;
        }
        self.orgs.retain(|o| o.id != b);
        // drop contacts that became exact duplicates (same email)
        let mut seen: HashMap<String, u64> = HashMap::new();
        let mut drop = vec![];
        for c in self.contacts.iter().filter(|c| c.org_id == a) {
            let e = c.email.trim().to_lowercase();
            if e.is_empty() {
                continue;
            }
            if seen.contains_key(&e) {
                drop.push(c.id);
            } else {
                seen.insert(e, c.id);
            }
        }
        self.contacts.retain(|c| !drop.contains(&c.id));
    }

    pub fn find_org_match(&self, name: &str, city: &str, website: &str) -> Option<u64> {
        let n = normalize(name);
        let c = normalize(city);
        let d = domain_of(website);
        self.orgs
            .iter()
            .find(|o| {
                (!d.is_empty() && domain_of(&o.website) == d)
                    || (normalize(&o.name) == n && (c.is_empty() || normalize(&o.city) == c || o.city.is_empty()))
            })
            .map(|o| o.id)
    }

    /// Delete a contact with everything attached to it (GDPR erasure).
    pub fn erase_contact(&mut self, id: u64, block: bool) {
        let email = self.contact(id).map(|c| c.email.clone()).unwrap_or_default();
        self.contacts.retain(|c| c.id != id);
        self.drafts.retain(|d| d.contact_id != id);
        self.activities.retain(|a| a.contact_id != id);
        self.followups.retain(|f| f.contact_id != id);
        for r in self.replies.iter_mut().filter(|r| r.contact_id == id) {
            r.contact_id = 0;
            r.body = "(gelöscht)".into();
            r.from = "(gelöscht)".into();
        }
        if block && !email.is_empty() && !self.is_blocked(&email) {
            self.blocklist.push(email.to_lowercase());
        }
        self.privacy_log.push(format!(
            "{}: Kontakt #{id} gelöscht{}",
            today(),
            if block { ", Adresse auf Sperrliste" } else { "" }
        ));
    }

    pub fn salutation_for(&self, c: &Contact, style: Salutation, language: &str) -> String {
        let en = language.to_lowercase().starts_with("en");
        let last = c.last_name.trim();
        let title = c.title.trim();
        if last.is_empty() {
            return if en { "Dear Sir or Madam".into() } else { "Sehr geehrte Damen und Herren".into() };
        }
        match (style, en) {
            (Salutation::Informell, true) => format!("Hi {}", if c.first_name.is_empty() { last } else { c.first_name.trim() }),
            (Salutation::Informell, false) => format!("Hallo {}", if c.first_name.is_empty() { last } else { c.first_name.trim() }),
            (_, true) => {
                let hon = match c.gender.as_str() {
                    "f" => "Ms",
                    "m" => "Mr",
                    _ => "",
                };
                let t = if style == Salutation::FormalTitel && !title.is_empty() { title } else { hon };
                if t.is_empty() {
                    format!("Dear {} {}", c.first_name.trim(), last)
                } else {
                    format!("Dear {t} {last}")
                }
            }
            (_, false) => {
                let t = if style == Salutation::FormalTitel && !title.is_empty() { format!("{title} ") } else { String::new() };
                match c.gender.as_str() {
                    "f" => format!("Sehr geehrte Frau {t}{last}"),
                    "m" => format!("Sehr geehrter Herr {t}{last}"),
                    _ => format!("Guten Tag {t}{} {last}", c.first_name.trim()).replace("  ", " "),
                }
            }
        }
    }

    pub fn fill_template(&self, text: &str, campaign: &Campaign, c: &Contact) -> String {
        let profile = self.profile(campaign.profile_id).cloned().unwrap_or_default();
        let org = self.org(c.org_id).cloned().unwrap_or_default();
        let job = self.jobs.iter().find(|j| j.org_id == org.id && j.active);
        let pairs = [
            ("{{anrede}}", self.salutation_for(c, profile.salutation, &profile.language)),
            ("{{vorname}}", c.first_name.clone()),
            ("{{nachname}}", c.last_name.clone()),
            ("{{funktion}}", c.role.clone()),
            ("{{organisation}}", org.name.clone()),
            ("{{ort}}", org.city.clone()),
            ("{{abteilung}}", if org.department.is_empty() { profile.specialization.clone() } else { org.department.clone() }),
            ("{{position}}", campaign.position.clone()),
            ("{{kandidat}}", campaign.candidate.clone()),
            ("{{stelle}}", job.map(|j| j.title.clone()).unwrap_or_else(|| campaign.position.clone())),
            ("{{absender}}", self.settings.sender_name.clone()),
            ("{{firma}}", self.settings.sender_company.clone()),
            ("{{signatur}}", self.settings.signature.clone()),
        ];
        let mut s = text.to_string();
        for (k, v) in pairs {
            s = s.replace(k, &v);
        }
        s
    }
}

// ---------- CSV ----------

pub fn parse_csv(text: &str) -> Vec<Vec<String>> {
    let first = text.lines().next().unwrap_or("");
    let sep = if first.matches(';').count() >= first.matches(',').count() && first.contains(';') {
        ';'
    } else if first.contains('\t') {
        '\t'
    } else {
        ','
    };
    let mut rows = vec![];
    let mut row = vec![];
    let mut field = String::new();
    let mut quoted = false;
    let mut chars = text.chars().peekable();
    while let Some(ch) = chars.next() {
        if quoted {
            if ch == '"' {
                if chars.peek() == Some(&'"') {
                    field.push('"');
                    chars.next();
                } else {
                    quoted = false;
                }
            } else {
                field.push(ch);
            }
        } else if ch == '"' {
            quoted = true;
        } else if ch == sep {
            row.push(std::mem::take(&mut field).trim().to_string());
        } else if ch == '\n' {
            row.push(std::mem::take(&mut field).trim().to_string());
            if row.iter().any(|f| !f.is_empty()) {
                rows.push(std::mem::take(&mut row));
            } else {
                row.clear();
            }
        } else if ch != '\r' {
            field.push(ch);
        }
    }
    row.push(field.trim().to_string());
    if row.iter().any(|f| !f.is_empty()) {
        rows.push(row);
    }
    rows
}

pub fn csv_escape(s: &str) -> String {
    if s.contains([';', '"', '\n', ',']) {
        format!("\"{}\"", s.replace('"', "\"\""))
    } else {
        s.to_string()
    }
}

pub const RESEARCH_COLUMNS: &str =
    "organisation;ort;region;land;website;abteilung;telefon_zentrale;vorname;nachname;titel;geschlecht;funktion;email;telefon;stelle;stellen_url;quelle";

#[derive(Default, Debug)]
pub struct ImportReport {
    pub new_orgs: usize,
    pub merged_orgs: usize,
    pub new_contacts: usize,
    pub updated_contacts: usize,
    pub blocked: usize,
    pub new_jobs: usize,
    pub skipped: usize,
}

fn col(header: &[String], names: &[&str]) -> Option<usize> {
    header.iter().position(|h| {
        let h = normalize(h).replace(' ', "_");
        names.iter().any(|n| h == *n)
    })
}


#[derive(Clone, Debug, Default, PartialEq)]
pub struct ResearchRow {
    pub organisation: String,
    pub city: String,
    pub region: String,
    pub country: String,
    pub website: String,
    pub department: String,
    pub org_phone: String,
    pub first_name: String,
    pub last_name: String,
    pub title: String,
    pub gender: String,
    pub role: String,
    pub email: String,
    pub phone: String,
    pub job: String,
    pub job_url: String,
    pub source: String,
}

impl ResearchRow {
    pub fn person(&self) -> String {
        let n = [self.title.trim(), self.first_name.trim(), self.last_name.trim()]
            .iter()
            .filter(|s| !s.is_empty())
            .cloned()
            .collect::<Vec<_>>()
            .join(" ");
        if n.is_empty() { self.role.clone() } else { n }
    }
    pub fn uncertain(&self) -> bool {
        let s = self.source.to_lowercase();
        s.contains("unsicher") || s.contains("uncertain")
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RowState {
    NewOrg,
    NewContact,
    KnownContact,
    Blocked,
}

pub fn parse_research(text: &str) -> Vec<ResearchRow> {
    let rows = parse_csv(text);
    let Some(hpos) = rows.iter().position(|r| col(r, &["organisation", "organization", "account_name", "firma", "unternehmen", "company"]).is_some()) else {
        return vec![];
    };
    let h = &rows[hpos];
    let ix = |names: &[&str]| col(h, names);
    let c_org = ix(&["organisation", "organization", "account_name", "firma", "klinik", "unternehmen", "company"]);
    let c_city = ix(&["ort", "stadt", "city", "billing_city"]);
    let c_region = ix(&["region", "bundesland", "kanton", "state", "billing_state"]);
    let c_country = ix(&["land", "country", "billing_country"]);
    let c_web = ix(&["website", "webseite", "url", "domain"]);
    let c_dep = ix(&["abteilung", "fachabteilung", "department", "spezialisierung"]);
    let c_orgphone = ix(&["telefon_zentrale", "zentrale", "org_phone"]);
    let c_first = ix(&["vorname", "first_name", "firstname"]);
    let c_last = ix(&["nachname", "last_name", "lastname", "name"]);
    let c_title = ix(&["titel", "title_akad", "akad_titel"]);
    let c_gender = ix(&["geschlecht", "gender", "anrede"]);
    let c_role = ix(&["funktion", "rolle", "position", "title", "job_title"]);
    let c_mail = ix(&["email", "e_mail", "mail"]);
    let c_phone = ix(&["telefon", "phone", "durchwahl"]);
    let c_job = ix(&["stelle", "stellenausschreibung", "job", "vacancy"]);
    let c_joburl = ix(&["stellen_url", "job_url", "stellenlink"]);
    let c_src = ix(&["quelle", "source", "quellen_url"]);
    rows.iter()
        .skip(hpos + 1)
        .map(|r| {
            let g = |c: Option<usize>| c.and_then(|i| r.get(i)).cloned().unwrap_or_default();
            ResearchRow {
                organisation: g(c_org),
                city: g(c_city),
                region: g(c_region),
                country: g(c_country),
                website: g(c_web),
                department: g(c_dep),
                org_phone: g(c_orgphone),
                first_name: g(c_first),
                last_name: g(c_last),
                title: g(c_title),
                gender: g(c_gender),
                role: g(c_role),
                email: g(c_mail),
                phone: g(c_phone),
                job: g(c_job),
                job_url: g(c_joburl),
                source: g(c_src),
            }
        })
        .filter(|r| !r.organisation.trim().is_empty() && !r.organisation.starts_with("```"))
        .collect()
}

impl Db {
    #[allow(dead_code)]
    pub fn import_research(&mut self, text: &str, campaign_id: u64) -> ImportReport {
        let rows = parse_research(text);
        let mut rep = self.import_rows(&rows, campaign_id);
        rep.skipped += parse_csv(text).len().saturating_sub(1).saturating_sub(rows.len());
        rep
    }

    /// How a research row relates to what is already stored.
    pub fn classify_row(&self, r: &ResearchRow) -> RowState {
        if self.is_blocked(&r.email) {
            return RowState::Blocked;
        }
        match self.find_org_match(&r.organisation, &r.city, &r.website) {
            None => RowState::NewOrg,
            Some(org_id) => {
                let e = r.email.trim().to_lowercase();
                let known = self.contacts.iter().any(|c| {
                    c.org_id == org_id
                        && ((!e.is_empty() && c.email.to_lowercase() == e)
                            || (!r.last_name.is_empty() && normalize(&c.last_name) == normalize(&r.last_name)))
                });
                if known {
                    RowState::KnownContact
                } else {
                    RowState::NewContact
                }
            }
        }
    }

    pub fn import_rows(&mut self, rows: &[ResearchRow], campaign_id: u64) -> ImportReport {
        let mut rep = ImportReport::default();
        let profile = self
            .campaign(campaign_id)
            .and_then(|c| self.profile(c.profile_id))
            .cloned()
            .unwrap_or_default();
        let now = today();
        let mut seen_orgs: Vec<u64> = vec![];
        for r in rows {
            if r.organisation.trim().is_empty() {
                rep.skipped += 1;
                continue;
            }
            let source = r.source.clone();
            let org_id = match self.find_org_match(&r.organisation, &r.city, &r.website) {
                Some(id) => {
                    let o = self.orgs.iter_mut().find(|o| o.id == id).unwrap();
                    for (f, v) in [
                        (&mut o.city, &r.city),
                        (&mut o.region, &r.region),
                        (&mut o.country, &r.country),
                        (&mut o.website, &r.website),
                        (&mut o.department, &r.department),
                        (&mut o.phone, &r.org_phone),
                    ] {
                        if f.is_empty() && !v.is_empty() {
                            *f = v.clone();
                        }
                    }
                    if o.source.is_empty() {
                        o.source = source.clone();
                    }
                    if campaign_id != 0 && !o.campaign_ids.contains(&campaign_id) {
                        o.campaign_ids.push(campaign_id);
                    }
                    if !seen_orgs.contains(&id) {
                        rep.merged_orgs += 1;
                        seen_orgs.push(id);
                    }
                    id
                }
                None => {
                    let id = self.new_id();
                    self.orgs.push(Organization {
                        id,
                        name: r.organisation.trim().to_string(),
                        org_type: profile.org_type.clone(),
                        department: if r.department.is_empty() { profile.specialization.clone() } else { r.department.clone() },
                        city: r.city.clone(),
                        region: r.region.clone(),
                        country: if r.country.is_empty() { profile.country.clone() } else { r.country.clone() },
                        website: r.website.clone(),
                        phone: r.org_phone.clone(),
                        source: source.clone(),
                        check: Check::Ungeprueft,
                        verified_on: String::new(),
                        campaign_ids: if campaign_id != 0 { vec![campaign_id] } else { vec![] },
                        ..Default::default()
                    });
                    rep.new_orgs += 1;
                    seen_orgs.push(id);
                    id
                }
            };
            if !r.email.is_empty() || !r.last_name.is_empty() || !r.role.is_empty() {
                if self.is_blocked(&r.email) {
                    rep.blocked += 1;
                } else {
                    let e = r.email.to_lowercase();
                    let existing = self.contacts.iter_mut().find(|c| {
                        c.org_id == org_id
                            && ((!e.is_empty() && c.email.to_lowercase() == e)
                                || (!r.last_name.is_empty() && normalize(&c.last_name) == normalize(&r.last_name)))
                    });
                    match existing {
                        Some(c) => {
                            if !r.role.is_empty() {
                                c.role = r.role.clone();
                            }
                            if !r.email.is_empty() && c.email != r.email {
                                c.email = r.email.clone();
                                c.check = Check::Ungeprueft;
                            }
                            if !r.phone.is_empty() {
                                c.phone = r.phone.clone();
                            }
                            if !source.is_empty() {
                                c.source = source.clone();
                            }
                            rep.updated_contacts += 1;
                        }
                        None => {
                            let id = self.new_id();
                            let gender = match normalize(&r.gender).as_str() {
                                "w" | "f" | "frau" | "female" | "weiblich" | "ms" | "mrs" => "f",
                                "m" | "herr" | "male" | "maennlich" | "mr" => "m",
                                _ => "",
                            };
                            self.contacts.push(Contact {
                                id,
                                org_id,
                                title: r.title.clone(),
                                first_name: r.first_name.clone(),
                                last_name: r.last_name.clone(),
                                gender: gender.into(),
                                role: r.role.clone(),
                                email: r.email.clone(),
                                phone: r.phone.clone(),
                                source: source.clone(),
                                check: Check::Ungeprueft,
                                verified_on: String::new(),
                                legal_basis: "Berechtigtes Interesse (Art. 6 Abs. 1 lit. f), dienstliche Kontaktdaten".into(),
                                created: now.clone(),
                                crm_id: String::new(),
                            });
                            rep.new_contacts += 1;
                        }
                    }
                }
            }
            if !r.job.is_empty()
                && !self.jobs.iter().any(|j| j.org_id == org_id && normalize(&j.title) == normalize(&r.job))
            {
                let id = self.new_id();
                self.jobs.push(Job {
                    id,
                    org_id,
                    title: r.job.clone(),
                    url: r.job_url.clone(),
                    found_on: now.clone(),
                    source: source.clone(),
                    active: true,
                });
                rep.new_jobs += 1;
            }
        }
        rep
    }

    /// Import a CRM account export (e.g. Zoho "Accounts" CSV). Matches by domain/name+city and stores the CRM id.
    pub fn import_crm(&mut self, text: &str) -> (usize, usize, Vec<String>) {
        let rows = parse_csv(text);
        let mut matched = 0;
        let mut only_crm = vec![];
        if rows.len() < 2 {
            return (0, 0, only_crm);
        }
        let h = &rows[0];
        let c_id = col(h, &["record_id", "id", "account_id", "crm_id"]);
        let c_name = col(h, &["account_name", "organisation", "name", "company", "firma"]);
        let c_city = col(h, &["billing_city", "ort", "city", "stadt"]);
        let c_web = col(h, &["website", "webseite", "domain"]);
        let Some(c_name) = c_name else { return (0, rows.len() - 1, only_crm) };
        for r in rows.iter().skip(1) {
            let g = |c: Option<usize>| c.and_then(|i| r.get(i)).cloned().unwrap_or_default();
            match self.find_org_match(&g(Some(c_name)), &g(c_city), &g(c_web)) {
                Some(id) => {
                    if let Some(o) = self.orgs.iter_mut().find(|o| o.id == id) {
                        let cid = g(c_id);
                        o.crm_id = if cid.is_empty() { "im CRM".into() } else { cid };
                    }
                    matched += 1;
                }
                None => only_crm.push(g(Some(c_name))),
            }
        }
        (matched, rows.len() - 1, only_crm)
    }

    pub fn export_crm_accounts(&self) -> String {
        let mut s = String::from("Record Id;Account Name;Account Type;Industry;Website;Phone;Billing City;Billing State;Billing Country;Description;Quelle;Prüfstatus;Zuletzt verifiziert\n");
        for o in &self.orgs {
            let row = [
                o.crm_id.clone(),
                o.name.clone(),
                o.org_type.clone(),
                o.department.clone(),
                o.website.clone(),
                o.phone.clone(),
                o.city.clone(),
                o.region.clone(),
                o.country.clone(),
                o.notes.clone(),
                o.source.clone(),
                o.check.label().into(),
                o.verified_on.clone(),
            ];
            s.push_str(&row.iter().map(|x| csv_escape(x)).collect::<Vec<_>>().join(";"));
            s.push('\n');
        }
        s
    }

    pub fn export_crm_contacts(&self) -> String {
        let mut s = String::from("Salutation;First Name;Last Name;Title;Email;Phone;Account Name;Lead Source;Prüfstatus;Zuletzt verifiziert;Rechtsgrundlage\n");
        for c in &self.contacts {
            let sal = match c.gender.as_str() {
                "f" => "Frau",
                "m" => "Herr",
                _ => "",
            };
            let row = [
                format!("{sal} {}", c.title).trim().to_string(),
                c.first_name.clone(),
                c.last_name.clone(),
                c.role.clone(),
                c.email.clone(),
                c.phone.clone(),
                self.org_name(c.org_id),
                c.source.clone(),
                c.check.label().into(),
                c.verified_on.clone(),
                c.legal_basis.clone(),
            ];
            s.push_str(&row.iter().map(|x| csv_escape(x)).collect::<Vec<_>>().join(";"));
            s.push('\n');
        }
        s
    }
}

// ---------- EML export (Outlook opens X-Unsent:1 files as drafts) ----------

fn b64(data: &[u8]) -> String {
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::new();
    for (n, chunk) in data.chunks(3).enumerate() {
        let b = [chunk[0], *chunk.get(1).unwrap_or(&0), *chunk.get(2).unwrap_or(&0)];
        let v = ((b[0] as u32) << 16) | ((b[1] as u32) << 8) | b[2] as u32;
        out.push(T[(v >> 18) as usize & 63] as char);
        out.push(T[(v >> 12) as usize & 63] as char);
        out.push(if chunk.len() > 1 { T[(v >> 6) as usize & 63] as char } else { '=' });
        out.push(if chunk.len() > 2 { T[v as usize & 63] as char } else { '=' });
        if (n + 1) % 19 == 0 {
            out.push_str("\r\n");
        }
    }
    out
}

fn header_word(s: &str) -> String {
    if s.is_ascii() {
        s.to_string()
    } else {
        format!("=?UTF-8?B?{}?=", b64(s.as_bytes()).replace("\r\n", ""))
    }
}

/// Returns (eml text, attachments that could not be read).
pub fn build_eml(from: &str, to: &str, subject: &str, body: &str, attachments: &[String]) -> (String, Vec<String>) {
    let boundary = "----=_RecruiterPro_boundary";
    let mut s = String::new();
    s.push_str("X-Unsent: 1\r\n");
    if !from.is_empty() {
        s.push_str(&format!("From: {from}\r\n"));
    }
    s.push_str(&format!("To: {to}\r\n"));
    s.push_str(&format!("Subject: {}\r\n", header_word(subject)));
    s.push_str("MIME-Version: 1.0\r\n");
    s.push_str(&format!("Content-Type: multipart/mixed; boundary=\"{boundary}\"\r\n\r\n"));
    s.push_str(&format!("--{boundary}\r\nContent-Type: text/plain; charset=utf-8\r\nContent-Transfer-Encoding: base64\r\n\r\n"));
    s.push_str(&b64(body.replace('\n', "\r\n").as_bytes()));
    s.push_str("\r\n");
    let mut missing = vec![];
    for a in attachments {
        let p = Path::new(a.trim());
        match std::fs::read(p) {
            Ok(bytes) => {
                let name = p.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
                let mime = if name.to_lowercase().ends_with(".pdf") { "application/pdf" } else { "application/octet-stream" };
                s.push_str(&format!(
                    "--{boundary}\r\nContent-Type: {mime}; name=\"{0}\"\r\nContent-Disposition: attachment; filename=\"{0}\"\r\nContent-Transfer-Encoding: base64\r\n\r\n",
                    header_word(&name)
                ));
                s.push_str(&b64(&bytes));
                s.push_str("\r\n");
            }
            Err(_) => missing.push(a.clone()),
        }
    }
    s.push_str(&format!("--{boundary}--\r\n"));
    (s, missing)
}

// ---------- storage ----------

pub fn data_dir() -> PathBuf {
    let home = std::env::var("HOME").or_else(|_| std::env::var("USERPROFILE")).unwrap_or_else(|_| ".".into());
    let base = if cfg!(target_os = "macos") {
        PathBuf::from(&home).join("Library/Application Support")
    } else if cfg!(windows) {
        std::env::var("APPDATA").map(PathBuf::from).unwrap_or_else(|_| PathBuf::from(&home))
    } else {
        PathBuf::from(&home).join(".local/share")
    };
    base.join("Recruiter Pro")
}

pub fn db_path() -> PathBuf {
    data_dir().join("datenbank.json")
}

pub fn load() -> Option<Db> {
    let text = std::fs::read_to_string(db_path()).ok()?;
    serde_json::from_str(&text).ok()
}

pub fn save(db: &Db) -> Result<(), String> {
    let dir = data_dir();
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let tmp = dir.join("datenbank.json.tmp");
    let text = serde_json::to_string_pretty(db).map_err(|e| e.to_string())?;
    std::fs::write(&tmp, text).map_err(|e| e.to_string())?;
    let path = db_path();
    if path.exists() {
        let _ = std::fs::copy(&path, dir.join("datenbank.backup.json"));
    }
    std::fs::rename(&tmp, &path).map_err(|e| e.to_string())
}

pub fn safe_file_name(s: &str) -> String {
    s.chars()
        .map(|c| if c.is_alphanumeric() || c == '-' || c == '_' { c } else { '_' })
        .collect::<String>()
        .chars()
        .take(60)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn import_dedupe_and_eml() {
        let mut db = crate::sample::sample_db();
        let camp = db.campaigns[0].id;
        let before = db.orgs.len();
        let csv = format!("{RESEARCH_COLUMNS}\nKlinikum Nordstadt;Nordstadt;;Deutschland;https://www.klinikum-nordstadt.example;Gefäßchirurgie;;Tim;Neu;;m;Oberarzt;t.neu@klinikum-nordstadt.example;;;;https://q.example\n\"Hospital Neu, Ost\";Oststadt;;Deutschland;https://neu.example;;;;;;;Personalabteilung;hr@neu.example;;Arzt (m/w/d);https://neu.example/j;https://neu.example\n");
        let rep = db.import_research(&csv, camp);
        assert_eq!(rep.new_orgs, 1);
        assert_eq!(rep.merged_orgs, 1);
        assert_eq!(rep.new_contacts, 2);
        assert_eq!(rep.new_jobs, 1);
        assert_eq!(db.orgs.len(), before + 1);
        // sample has "Klinikum Nordstadt" and "Klinikum Nordstadt gGmbH" -> duplicate
        let d = db.find_duplicates();
        assert!(!d.is_empty());
        let (a, b) = (d[0].a, d[0].b);
        db.merge_orgs(a, b);
        assert!(db.org(b).is_none());
        // blocklist skips import
        db.blocklist.push("hr@neu.example".into());
        let rep2 = db.import_research(&format!("{RESEARCH_COLUMNS}\nHospital Neu;Oststadt;;;;;;;Zweit;;;HR;hr@neu.example;;;;x\n"), camp);
        assert_eq!(rep2.blocked, 1);
        let (eml, missing) = build_eml("A <a@x.example>", "b@y.example", "Größe", "Hallo\nWelt", &["/nope.pdf".into()]);
        assert!(eml.starts_with("X-Unsent: 1"));
        assert_eq!(missing.len(), 1);
        assert_eq!(date_from_days(days_from_date("2026-12-03").unwrap()), "2026-12-03");
        assert_eq!(add_days("2026-12-30", 3), "2027-01-02");
    }
}
