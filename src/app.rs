use crate::ai::{self, AiRequest, AiResult, EngineSettings, Keys, Provider};
use crate::model::*;
use crate::sample;
use eframe::egui::{self, Color32, CornerRadius, FontFamily, Margin, RichText, Stroke};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::mpsc::Receiver;

pub const ACCENT: Color32 = Color32::from_rgb(47, 84, 235);
pub const ACCENT_SOFT: Color32 = Color32::from_rgb(234, 239, 255);
pub const NAV_BG: Color32 = Color32::from_rgb(16, 22, 38);
pub const NAV_TEXT: Color32 = Color32::from_rgb(184, 192, 210);
pub const PAGE_BG: Color32 = Color32::from_rgb(245, 246, 250);
pub const BORDER: Color32 = Color32::from_rgb(226, 229, 237);
pub const TEXT: Color32 = Color32::from_rgb(24, 29, 43);
pub const MUTED: Color32 = Color32::from_rgb(104, 112, 130);
pub const GREEN: Color32 = Color32::from_rgb(18, 140, 88);
pub const ORANGE: Color32 = Color32::from_rgb(205, 115, 10);
pub const RED: Color32 = Color32::from_rgb(205, 45, 60);
pub const PURPLE: Color32 = Color32::from_rgb(120, 70, 210);

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Page {
    Start,
    Auftrag,
    Recherche,
    Pruefen,
    Anschreiben,
    Nachhalten,
    Datenbank,
    Datenschutz,
    Einstellungen,
    Hilfe,
}

impl Page {
    pub const STEPS: [(Page, &'static str, &'static str); 5] = [
        (Page::Auftrag, "Auftrag", "Wen suchst du für wen?"),
        (Page::Recherche, "Recherche", "Organisationen & Kontakte finden"),
        (Page::Pruefen, "Prüfen & Abgleichen", "Stichproben, Dubletten, CRM"),
        (Page::Anschreiben, "Anschreiben", "Entwürfe, Freigabe, Outlook"),
        (Page::Nachhalten, "Nachhalten", "Wiedervorlagen & Antworten"),
    ];
    pub fn title(self) -> &'static str {
        match self {
            Page::Start => "Start",
            Page::Auftrag => "Schritt 1 · Auftrag",
            Page::Recherche => "Schritt 2 · Recherche",
            Page::Pruefen => "Schritt 3 · Prüfen & Abgleichen",
            Page::Anschreiben => "Schritt 4 · Anschreiben & Freigabe",
            Page::Nachhalten => "Schritt 5 · Nachhalten",
            Page::Datenbank => "Datenbank",
            Page::Datenschutz => "Datenschutz",
            Page::Einstellungen => "Einstellungen",
            Page::Hilfe => "Hilfe & Konzept",
        }
    }
    pub fn from_arg(s: &str) -> Page {
        match normalize(s).as_str() {
            "auftrag" | "kampagne" | "1" => Page::Auftrag,
            "recherche" | "2" => Page::Recherche,
            "pruefen" | "abgleich" | "3" => Page::Pruefen,
            "anschreiben" | "4" => Page::Anschreiben,
            "nachhalten" | "rueckmeldungen" | "5" => Page::Nachhalten,
            "datenbank" | "kontakte" | "organisationen" => Page::Datenbank,
            "datenschutz" => Page::Datenschutz,
            "einstellungen" | "engines" => Page::Einstellungen,
            "hilfe" | "konzept" => Page::Hilfe,
            _ => Page::Start,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum DbTab {
    Orgs,
    Contacts,
    Jobs,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SetTab {
    Engines,
    Profiles,
    Templates,
    Sender,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum JobKind {
    Research,
    Verify(u64),
    Personalize(u64),
    Classify(u64),
    Profile,
    Test(Provider),
    Models(Provider),
}

pub enum JobOut {
    Ai(Result<AiResult, String>),
    Models(Result<Vec<String>, String>),
}

pub struct Job {
    pub kind: JobKind,
    pub started: f64,
    pub rx: Receiver<JobOut>,
}

#[derive(Clone, Default)]
pub struct VerifyOutcome {
    pub status: String,
    pub corrections: Vec<(String, String)>,
    pub source: String,
    pub note: String,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Role {
    Research,
    Writing,
}

pub struct RecruiterApp {
    pub(crate) db: Db,
    pub(crate) keys: Keys,
    pub(crate) page: Page,
    pub(crate) db_tab: DbTab,
    pub(crate) set_tab: SetTab,
    pub(crate) persist: bool,
    pub(crate) dirty: bool,
    pub(crate) sample_mode: bool,
    pub(crate) campaign: u64,
    pub(crate) sel_profile: u64,
    pub(crate) sel_org: u64,
    pub(crate) sel_contact: u64,
    pub(crate) sel_draft: u64,
    pub(crate) search: String,
    pub(crate) check_filter: Option<Check>,
    // research
    pub(crate) batch: u32,
    pub(crate) region: String,
    pub(crate) prompt: String,
    pub(crate) import_text: String,
    pub(crate) review: Vec<(ResearchRow, bool)>,
    pub(crate) review_raw: String,
    pub(crate) research_error: Option<String>,
    pub(crate) last_import: Option<String>,
    // checks
    pub(crate) verify: HashMap<u64, VerifyOutcome>,
    pub(crate) crm_text: String,
    pub(crate) crm_only: Vec<String>,
    // drafts
    pub(crate) template_id: u64,
    pub(crate) only_verified: bool,
    // contacts
    pub(crate) note_text: String,
    pub(crate) followup_days: i64,
    // replies
    pub(crate) reply_from: String,
    pub(crate) reply_subject: String,
    pub(crate) reply_body: String,
    pub(crate) block_input: String,
    // auftrag
    pub(crate) profile_wish: String,
    // settings
    pub(crate) confirm_reset: bool,
    pub(crate) show_key: Option<Provider>,
    pub(crate) engine_status: HashMap<Provider, Result<String, String>>,
    pub(crate) model_lists: HashMap<Provider, Vec<String>>,
    // runtime
    pub(crate) jobs: Vec<Job>,
    pub(crate) toast: Option<(String, f64, bool)>,
    pub(crate) screenshot: Option<PathBuf>,
    pub(crate) frames: u32,
}

impl RecruiterApp {
    pub fn new(cc: &eframe::CreationContext<'_>, screenshot: Option<PathBuf>, page: Page) -> Self {
        setup_style(&cc.egui_ctx);
        let demo = screenshot.is_some();
        let (db, sample_mode, persist) = if demo {
            (sample::sample_db(), true, false)
        } else {
            match load() {
                Some(db) => (db, false, true),
                None => (sample::sample_db(), true, true),
            }
        };
        let keys = if demo {
            let mut k = Keys::default();
            k.0.insert("anthropic".into(), "demo".into());
            k
        } else {
            Keys::load()
        };
        let campaign = db.campaigns.first().map(|c| c.id).unwrap_or(0);
        let template_id = db.campaigns.first().map(|c| c.template_id).or(db.templates.first().map(|t| t.id)).unwrap_or(0);
        let sel_draft = db.drafts.iter().find(|d| d.state == DraftState::Entwurf).map(|d| d.id).unwrap_or(0);
        let mut app = Self {
            sel_contact: db.contacts.first().map(|c| c.id).unwrap_or(0),
            sel_org: db.orgs.first().map(|c| c.id).unwrap_or(0),
            sel_profile: db.profiles.first().map(|c| c.id).unwrap_or(0),
            db,
            keys,
            page,
            db_tab: DbTab::Contacts,
            set_tab: SetTab::Engines,
            persist,
            dirty: false,
            sample_mode,
            campaign,
            sel_draft,
            search: String::new(),
            check_filter: None,
            batch: 15,
            region: String::new(),
            prompt: String::new(),
            import_text: String::new(),
            review: vec![],
            review_raw: String::new(),
            research_error: None,
            last_import: None,
            verify: HashMap::new(),
            crm_text: String::new(),
            crm_only: vec![],
            template_id,
            only_verified: false,
            note_text: String::new(),
            followup_days: 7,
            reply_from: String::new(),
            reply_subject: String::new(),
            reply_body: String::new(),
            block_input: String::new(),
            profile_wish: String::new(),
            confirm_reset: false,
            show_key: None,
            engine_status: HashMap::new(),
            model_lists: HashMap::new(),
            jobs: vec![],
            toast: None,
            screenshot,
            frames: 0,
        };
        if demo {
            app.region = "Baden-Württemberg".into();
            let rows = parse_research(sample::DEMO_RESEARCH);
            app.review = rows.into_iter().map(|r| (r, true)).collect();
            for (r, sel) in app.review.iter_mut() {
                *sel = app.db.classify_row(r) != RowState::Blocked;
            }
            app.db.settings.used_tokens = 48_210;
            app.engine_status.insert(Provider::Anthropic, Ok("Verbunden mit claude-sonnet-5-5".into()));
            if let Some(c) = app.db.contacts.get(3) {
                app.verify.insert(c.id, VerifyOutcome { status: "abweichend".into(), corrections: vec![("funktion".into(), "Leitung Ärztliches Recruiting".into())], source: "https://kkh-talheim.example/team".into(), note: "Funktion wurde laut Teamseite umbenannt.".into() });
            }
        }
        app.prompt = app.build_prompt(true);
        app
    }

    // ---------------- state helpers ----------------

    pub(crate) fn notify(&mut self, ctx: &egui::Context, msg: impl Into<String>) {
        self.toast = Some((msg.into(), ctx.input(|i| i.time) + 5.0, false));
    }
    pub(crate) fn notify_err(&mut self, ctx: &egui::Context, msg: impl Into<String>) {
        self.toast = Some((msg.into(), ctx.input(|i| i.time) + 9.0, true));
    }
    pub(crate) fn changed(&mut self) {
        self.dirty = true;
    }
    fn save_if_dirty(&mut self) {
        if self.dirty && self.persist && save(&self.db).is_ok() {
            self.sample_mode = false;
        }
        self.dirty = false;
    }
    pub(crate) fn current_campaign(&self) -> Option<Campaign> {
        self.db.campaign(self.campaign).cloned()
    }
    pub(crate) fn current_profile(&self) -> Profile {
        self.current_campaign().and_then(|c| self.db.profile(c.profile_id).cloned()).unwrap_or_default()
    }
    pub(crate) fn campaign_org_ids(&self) -> Vec<u64> {
        self.db.orgs.iter().filter(|o| o.campaign_ids.contains(&self.campaign)).map(|o| o.id).collect()
    }
    pub(crate) fn engine(&self, p: Provider) -> EngineSettings {
        self.db.settings.engines.iter().find(|e| e.provider == p).cloned().unwrap_or_else(|| EngineSettings::default_for(p))
    }
    pub(crate) fn engine_mut(&mut self, p: Provider) -> &mut EngineSettings {
        if !self.db.settings.engines.iter().any(|e| e.provider == p) {
            self.db.settings.engines.push(EngineSettings::default_for(p));
        }
        self.db.settings.engines.iter_mut().find(|e| e.provider == p).unwrap()
    }
    pub(crate) fn engine_ready(&self, p: Provider) -> bool {
        if p == Provider::Custom {
            !self.engine(p).base_url.trim().is_empty()
        } else {
            !self.keys.get(p).is_empty()
        }
    }
    pub(crate) fn role_provider(&self, role: Role) -> Provider {
        match role {
            Role::Research => self.db.settings.research_engine,
            Role::Writing => self.db.settings.writing_engine,
        }
    }
    pub(crate) fn role_label(&self, role: Role) -> String {
        let p = self.role_provider(role);
        let e = self.engine(p);
        format!("{} · {}", p.short(), if e.model.is_empty() { p.default_model().to_string() } else { e.model })
    }
    pub(crate) fn busy(&self, k: JobKind) -> bool {
        self.jobs.iter().any(|j| j.kind == k)
    }
    pub(crate) fn job_elapsed(&self, k: JobKind, now: f64) -> Option<f64> {
        self.jobs.iter().find(|j| j.kind == k).map(|j| now - j.started)
    }

    /// Start an AI request on a background thread. Returns false (with a message) if no engine is ready.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn start_ai(&mut self, ctx: &egui::Context, kind: JobKind, role: Role, system: String, prompt: String, web: bool, max_tokens: u32) -> bool {
        let p = self.role_provider(role);
        if !self.engine_ready(p) {
            self.notify_err(ctx, format!("{} ist noch nicht eingerichtet. Öffne Einstellungen → AI-Engines.", p.short()));
            return false;
        }
        if self.screenshot.is_some() {
            return false;
        }
        let req = AiRequest { engine: self.engine(p), key: self.keys.get(p), system, prompt, web: web && p.web_search(), max_tokens };
        let c = ctx.clone();
        let rx = ai::spawn(move || {
            let r = ai::run(&req);
            c.request_repaint();
            JobOut::Ai(r)
        });
        self.jobs.push(Job { kind, started: ctx.input(|i| i.time), rx });
        true
    }

    pub(crate) fn start_test(&mut self, ctx: &egui::Context, p: Provider) {
        let req = AiRequest {
            engine: self.engine(p),
            key: self.keys.get(p),
            system: String::new(),
            prompt: "Antworte nur mit dem Wort OK.".into(),
            web: false,
            max_tokens: 20,
        };
        let c = ctx.clone();
        let rx = ai::spawn(move || {
            let r = ai::run(&req);
            c.request_repaint();
            JobOut::Ai(r)
        });
        self.engine_status.remove(&p);
        self.jobs.push(Job { kind: JobKind::Test(p), started: ctx.input(|i| i.time), rx });
    }

    pub(crate) fn start_models(&mut self, ctx: &egui::Context, p: Provider) {
        let e = self.engine(p);
        let key = self.keys.get(p);
        let c = ctx.clone();
        let rx = ai::spawn(move || {
            let r = ai::list_models(&e, &key);
            c.request_repaint();
            JobOut::Models(r)
        });
        self.jobs.push(Job { kind: JobKind::Models(p), started: ctx.input(|i| i.time), rx });
    }

    fn poll_jobs(&mut self, ctx: &egui::Context) {
        let mut done = vec![];
        for (i, j) in self.jobs.iter().enumerate() {
            if let Ok(out) = j.rx.try_recv() {
                done.push((i, j.kind, out));
            }
        }
        for (i, _, _) in done.iter().rev() {
            self.jobs.remove(*i);
        }
        for (_, kind, out) in done {
            match out {
                JobOut::Models(r) => {
                    if let JobKind::Models(p) = kind {
                        match r {
                            Ok(list) if !list.is_empty() => {
                                let n = list.len();
                                self.model_lists.insert(p, list);
                                self.notify(ctx, format!("{n} Modelle gefunden"));
                            }
                            Ok(_) => self.notify_err(ctx, "Keine Modelle gefunden"),
                            Err(e) => self.notify_err(ctx, e),
                        }
                    }
                }
                JobOut::Ai(r) => {
                    if let Ok(res) = &r {
                        self.db.settings.used_tokens += res.tokens;
                        self.changed();
                    }
                    self.handle_ai(ctx, kind, r);
                }
            }
        }
        if !self.jobs.is_empty() {
            ctx.request_repaint_after(std::time::Duration::from_millis(250));
        }
    }

    fn handle_ai(&mut self, ctx: &egui::Context, kind: JobKind, r: Result<AiResult, String>) {
        let res = match r {
            Ok(res) => res,
            Err(e) => {
                match kind {
                    JobKind::Test(p) => {
                        self.engine_status.insert(p, Err(e));
                    }
                    JobKind::Research => self.research_error = Some(e),
                    _ => self.notify_err(ctx, e),
                }
                return;
            }
        };
        match kind {
            JobKind::Test(p) => {
                let model = self.engine(p).model;
                self.engine_status.insert(p, Ok(format!("Verbunden mit {model}")));
            }
            JobKind::Research => {
                let csv = ai::extract_csv(&res.text);
                let rows = parse_research(&csv);
                self.review_raw = res.text.clone();
                if rows.is_empty() {
                    self.research_error = Some("Die Engine hat keine verwertbare Tabelle geliefert. Unten siehst du ihre Antwort. Versuche es mit einer kleineren Region oder einer anderen Engine.".into());
                } else {
                    let n = rows.len();
                    self.review = rows.into_iter().map(|r| (r, true)).collect();
                    for (r, sel) in self.review.iter_mut() {
                        *sel = self.db.classify_row(r) != RowState::Blocked;
                    }
                    self.notify(ctx, format!("{n} Treffer gefunden ({} Websuchen). Bitte kurz durchsehen und übernehmen.", res.searches));
                }
            }
            JobKind::Verify(cid) => {
                let Some(v) = ai::extract_json(&res.text) else {
                    self.verify.insert(cid, VerifyOutcome { status: "unklar".into(), note: res.text.chars().take(240).collect(), ..Default::default() });
                    return;
                };
                let mut corrections = vec![];
                if let Some(obj) = v.get("korrekturen").and_then(|k| k.as_object()) {
                    for (k, val) in obj {
                        if let Some(s) = val.as_str() {
                            if !s.trim().is_empty() {
                                corrections.push((k.clone(), s.trim().to_string()));
                            }
                        }
                    }
                }
                self.verify.insert(cid, VerifyOutcome { status: ai::js(&v, "status"), corrections, source: ai::js(&v, "quelle"), note: ai::js(&v, "hinweis") });
            }
            JobKind::Personalize(did) => {
                let v = ai::extract_json(&res.text);
                if let (Some(v), Some(d)) = (v, self.db.drafts.iter_mut().find(|d| d.id == did)) {
                    if d.state == DraftState::Entwurf {
                        let subj = ai::js(&v, "betreff");
                        let body = ai::js(&v, "text");
                        if !body.is_empty() {
                            d.body = body;
                        }
                        if !subj.is_empty() {
                            d.subject = subj;
                        }
                        self.changed();
                        self.notify(ctx, "Entwurf personalisiert. Bitte lesen, bevor du freigibst.");
                    }
                } else {
                    self.notify_err(ctx, "Die Engine hat keinen verwertbaren Text geliefert.");
                }
            }
            JobKind::Classify(rid) => {
                let hint = match ai::extract_json(&res.text) {
                    Some(v) => format!("{}|{}", ai::js(&v, "ergebnis"), ai::js(&v, "begruendung")),
                    None => format!("|{}", res.text.chars().take(200).collect::<String>()),
                };
                if let Some(r) = self.db.replies.iter_mut().find(|r| r.id == rid) {
                    r.ai_hint = hint;
                    self.changed();
                }
            }
            JobKind::Profile => match ai::extract_json(&res.text).and_then(|v| serde_json::from_value::<Profile>(v).ok()) {
                Some(mut p) => {
                    p.id = self.db.new_id();
                    if p.retention_days <= 0 {
                        p.retention_days = 365;
                    }
                    if p.followup_days <= 0 {
                        p.followup_days = 10;
                    }
                    let pid = p.id;
                    let name = p.name.clone();
                    self.db.profiles.push(p);
                    if let Some(c) = self.db.campaigns.iter_mut().find(|c| c.id == self.campaign) {
                        c.profile_id = pid;
                    }
                    self.sel_profile = pid;
                    self.profile_wish.clear();
                    self.changed();
                    self.notify(ctx, format!("Zielgruppe „{name}“ angelegt. Prüfe die Angaben kurz."));
                }
                None => self.notify_err(ctx, "Die Engine hat kein verwertbares Profil geliefert. Formuliere den Wunsch etwas genauer."),
            },
            JobKind::Models(_) => {}
        }
    }

    // ---------------- prompts ----------------

    pub(crate) fn build_prompt(&self, for_copy: bool) -> String {
        let Some(c) = self.current_campaign() else {
            return "Lege zuerst in Schritt 1 einen Auftrag an.".into();
        };
        let p = self.current_profile();
        let region = if self.region.trim().is_empty() { p.region.clone() } else { self.region.trim().to_string() };
        let known: Vec<String> = self
            .db
            .orgs
            .iter()
            .filter(|o| o.campaign_ids.contains(&c.id))
            .take(80)
            .map(|o| format!("{} ({})", o.name, o.city))
            .collect();
        let known = if known.is_empty() { "keine".to_string() } else { known.join("; ") };
        let en = p.language.to_lowercase().starts_with("en");
        let intro = if for_copy {
            if en { "Use web search for this task.\n\n" } else { "Nutze für diese Aufgabe die Websuche.\n\n" }
        } else {
            ""
        };
        if en {
            format!(
"{intro}Find organisations of type \"{ot}\" in {co} (region: {re}) that have the department or specialisation \"{sp}\".

For each organisation:
1. Confirm on the official website that the department exists.
2. List contacts in these roles: {ro}. Business contact data only (name, function, business email, phone). No private data.
3. Look for current job openings matching \"{pos}\" (search terms: {te}).

Preferred sources: {so}.
Give the exact source URL for EVERY row. Do not invent anything: an empty field is better than a guess. Never guess email patterns. Mark uncertain rows by adding \"(uncertain)\" to the source column.
Deliver at most {n} organisations in this run.
Already known (only include again if you found new contacts): {known}

Output ONLY a semicolon-separated CSV inside a ```csv code block with exactly this header row:
{cols}
One row per contact person. geschlecht: w, m or empty.",
                ot = p.org_type, co = p.country, re = region, sp = p.specialization, ro = p.roles, pos = c.position,
                te = p.search_terms, so = p.source_types, n = self.batch, cols = RESEARCH_COLUMNS)
        } else {
            format!(
"{intro}Finde Organisationen vom Typ „{ot}“ in {co} (Region: {re}) mit der Abteilung bzw. Spezialisierung „{sp}“.

Für jede Organisation:
1. Bestätige auf der offiziellen Website, dass es die Abteilung gibt.
2. Nenne Ansprechpartner in diesen Rollen: {ro}. Nur dienstliche Kontaktdaten (Name, Funktion, dienstliche E-Mail, Telefon). Keine privaten Daten.
3. Suche aktuelle Stellenausschreibungen passend zu „{pos}“ (Suchbegriffe: {te}).

Bevorzugte Quellen: {so}.
Gib zu JEDER Zeile die konkrete Quell-URL an. Erfinde nichts: ein leeres Feld ist besser als eine geratene Angabe. Rate keine E-Mail-Muster. Markiere unsichere Zeilen, indem du in der Spalte quelle „(unsicher)“ ergänzt.
Liefere in diesem Durchlauf höchstens {n} Organisationen.
Bereits bekannt (nur erneut liefern, wenn du neue Kontakte gefunden hast): {known}

Gib ausschließlich eine CSV mit Semikolon in einem ```csv-Codeblock aus, mit genau dieser Kopfzeile:
{cols}
Eine Zeile pro Ansprechpartner. geschlecht: w, m oder leer.",
                ot = p.org_type, co = p.country, re = region, sp = p.specialization, ro = p.roles, pos = c.position,
                te = p.search_terms, so = p.source_types, n = self.batch, cols = RESEARCH_COLUMNS)
        }
    }

    // ---------------- progress ----------------

    pub(crate) fn step_done(&self, page: Page) -> bool {
        let orgs = self.campaign_org_ids();
        let contacts: Vec<&Contact> = self.db.contacts.iter().filter(|c| orgs.contains(&c.org_id)).collect();
        let cid = self.campaign;
        match page {
            Page::Auftrag => self.current_campaign().is_some_and(|c| !c.position.trim().is_empty() && self.db.profile(c.profile_id).is_some()),
            Page::Recherche => !orgs.is_empty(),
            Page::Pruefen => {
                let verified = contacts.iter().filter(|c| c.check != Check::Ungeprueft).count();
                !contacts.is_empty() && verified * 5 >= contacts.len() && self.db.find_duplicates().is_empty()
            }
            Page::Anschreiben => self.db.drafts.iter().any(|d| d.campaign_id == cid && matches!(d.state, DraftState::Exportiert | DraftState::Versendet)),
            Page::Nachhalten => {
                self.db.drafts.iter().any(|d| d.campaign_id == cid && d.state == DraftState::Versendet)
                    && !self.db.followups.iter().any(|f| !f.done && f.due <= today())
                    && !self.db.replies.iter().any(|r| r.outcome.is_empty())
            }
            _ => false,
        }
    }

    /// The single most useful thing to do now: (headline, explanation, button, target page).
    pub(crate) fn next_action(&self) -> (String, String, String, Page) {
        let any_engine = Provider::ALL.iter().any(|p| self.engine_ready(*p));
        if !any_engine {
            return ("Verbinde eine AI-Engine".into(), "Damit die App selbst im Web recherchieren und Texte schreiben kann, braucht sie einen Schlüssel für Claude, ChatGPT, Gemini oder Perplexity. Ohne Engine geht es auch: Dann kopierst du Aufträge in dein AI-Abo.".into(), "Engine einrichten".into(), Page::Einstellungen);
        }
        let Some(c) = self.current_campaign() else {
            return ("Lege deinen ersten Auftrag an".into(), "Ein Auftrag beschreibt, wen du vermitteln willst und welche Organisationen du suchst.".into(), "Auftrag anlegen".into(), Page::Auftrag);
        };
        if !self.step_done(Page::Auftrag) {
            return ("Beschreibe deinen Auftrag".into(), format!("Für „{}“ fehlen noch Position oder Zielgruppe.", c.name), "Zu Schritt 1".into(), Page::Auftrag);
        }
        if !self.review.is_empty() {
            return ("Recherche-Ergebnisse übernehmen".into(), format!("{} Treffer warten auf deine Durchsicht.", self.review.len()), "Ergebnisse ansehen".into(), Page::Recherche);
        }
        let orgs = self.campaign_org_ids();
        if orgs.is_empty() {
            return ("Starte die erste Recherche".into(), "Die Engine sucht passende Organisationen, Ansprechpartner und offene Stellen, mit Quelle pro Zeile.".into(), "Zu Schritt 2".into(), Page::Recherche);
        }
        if !self.step_done(Page::Pruefen) {
            let dups = self.db.find_duplicates().len();
            let msg = if dups > 0 { format!("{dups} mögliche Dublette(n) und ungeprüfte Kontakte.") } else { "Prüfe stichprobenartig, ob Namen und Adressen stimmen, bevor du schreibst.".into() };
            return ("Stichproben prüfen".into(), msg, "Zu Schritt 3".into(), Page::Pruefen);
        }
        let drafts: Vec<&Draft> = self.db.drafts.iter().filter(|d| d.campaign_id == c.id).collect();
        if drafts.is_empty() {
            return ("Anschreiben erstellen".into(), "Aus deiner Vorlage entstehen persönliche Entwürfe für jeden geprüften Kontakt.".into(), "Zu Schritt 4".into(), Page::Anschreiben);
        }
        let open = drafts.iter().filter(|d| d.state == DraftState::Entwurf).count();
        if open > 0 {
            return (format!("{open} Entwürfe freigeben"), "Lies jeden Entwurf und gib ihn frei. Erst dann kann er als Outlook-Entwurf exportiert werden.".into(), "Zur Freigabe".into(), Page::Anschreiben);
        }
        let approved = drafts.iter().filter(|d| d.state == DraftState::Freigegeben).count();
        if approved > 0 {
            return (format!("{approved} freigegebene Entwürfe exportieren"), "Exportiere sie als Outlook-Entwurf und sende sie aus deinem Postfach.".into(), "Zum Export".into(), Page::Anschreiben);
        }
        let due = self.db.followups.iter().filter(|f| !f.done && f.due <= today()).count();
        let replies = self.db.replies.iter().filter(|r| r.outcome.is_empty()).count();
        if due + replies > 0 {
            return ("Nachhalten".into(), format!("{due} fällige Wiedervorlage(n), {replies} offene Rückmeldung(en)."), "Zu Schritt 5".into(), Page::Nachhalten);
        }
        ("Alles erledigt".into(), "Recherchiere die nächste Region oder lege einen neuen Auftrag an.".into(), "Weitere Region recherchieren".into(), Page::Recherche)
    }
}

// ---------------- style & widgets ----------------

pub(crate) fn bold_family() -> FontFamily {
    FontFamily::Name("bold".into())
}

pub(crate) fn b(text: impl Into<String>) -> RichText {
    RichText::new(text).family(bold_family()).color(TEXT)
}

fn setup_style(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    fonts.font_data.insert("inter".into(), std::sync::Arc::new(egui::FontData::from_static(include_bytes!("../assets/fonts/Inter-Regular.ttf"))));
    fonts.font_data.insert("inter_bold".into(), std::sync::Arc::new(egui::FontData::from_static(include_bytes!("../assets/fonts/Inter-Bold.ttf"))));
    let fallback = fonts.families.get(&FontFamily::Proportional).cloned().unwrap_or_default();
    fonts.families.entry(FontFamily::Proportional).or_default().insert(0, "inter".into());
    let mut bold = vec!["inter_bold".to_string()];
    bold.extend(fallback);
    fonts.families.insert(bold_family(), bold);
    ctx.set_fonts(fonts);

    ctx.set_theme(egui::Theme::Light);
    ctx.all_styles_mut(|s| {
        s.spacing.item_spacing = egui::vec2(8.0, 8.0);
        s.spacing.button_padding = egui::vec2(12.0, 6.0);
        s.spacing.interact_size.y = 30.0;
        s.visuals.panel_fill = PAGE_BG;
        s.visuals.window_fill = Color32::WHITE;
        s.visuals.override_text_color = Some(TEXT);
        s.visuals.extreme_bg_color = Color32::from_rgb(250, 251, 253);
        s.visuals.selection.bg_fill = Color32::from_rgb(214, 224, 255);
        s.visuals.selection.stroke = Stroke::new(1.0, ACCENT);
        s.visuals.hyperlink_color = ACCENT;
        for w in [&mut s.visuals.widgets.inactive, &mut s.visuals.widgets.hovered, &mut s.visuals.widgets.active, &mut s.visuals.widgets.open] {
            w.corner_radius = CornerRadius::same(7);
        }
        s.visuals.widgets.inactive.weak_bg_fill = Color32::from_rgb(237, 239, 245);
        s.visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, BORDER);
        s.visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, BORDER);
        s.text_styles.insert(egui::TextStyle::Body, egui::FontId::proportional(14.5));
        s.text_styles.insert(egui::TextStyle::Button, egui::FontId::proportional(14.0));
        s.text_styles.insert(egui::TextStyle::Small, egui::FontId::proportional(12.0));
        s.text_styles.insert(egui::TextStyle::Monospace, egui::FontId::monospace(12.5));
        s.text_styles.insert(egui::TextStyle::Heading, egui::FontId::new(24.0, bold_family()));
    });
}

pub(crate) fn card<R>(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
    egui::Frame::new()
        .fill(Color32::WHITE)
        .stroke(Stroke::new(1.0, BORDER))
        .corner_radius(CornerRadius::same(12))
        .inner_margin(Margin::same(18))
        .show(ui, |ui| {
            let w = ui.available_width();
            ui.set_min_width(w);
            ui.set_max_width(w);
            // left-aligned, never justified (columns would stretch text and buttons)
            ui.with_layout(egui::Layout::top_down(egui::Align::Min), add).inner
        })
        .inner
}

pub(crate) fn section(ui: &mut egui::Ui, title: &str) {
    ui.label(b(title).size(16.5));
}

pub(crate) fn hint(ui: &mut egui::Ui, text: &str) {
    // a plain top-down layout keeps wrapped text left-aligned (columns would justify it)
    ui.with_layout(egui::Layout::top_down(egui::Align::Min), |ui| {
        ui.label(RichText::new(text).color(MUTED).size(13.0));
    });
}

/// A small status pill. Drawn as one widget so wrapped rows can break before it.
pub(crate) fn chip(ui: &mut egui::Ui, text: &str, color: Color32) {
    pill(ui, RichText::new(text).color(color).size(12.5), color.gamma_multiply(0.12));
}

/// A check mark drawn with lines, scaled to the circle it sits in (same look with every font).
pub(crate) fn logo(ui: &mut egui::Ui, size: f32) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(size, size), egui::Sense::hover());
    let p = ui.painter();
    p.rect_filled(rect, CornerRadius::same((size * 0.26) as u8), ACCENT);
    let at = |x: f32, y: f32| rect.min + egui::vec2(x * size, y * size);
    let w = Color32::WHITE;
    let (c, r) = (at(0.45, 0.45), 0.205 * size);
    let handle = Stroke::new(0.095 * size, w);
    p.line_segment([at(0.60, 0.60), at(0.75, 0.75)], handle);
    p.circle_filled(at(0.75, 0.75), 0.0475 * size, w);
    p.circle_stroke(c, r - 0.0325 * size, Stroke::new(0.065 * size, w));
    p.circle_filled(at(0.45, 0.405), 0.058 * size, w);
    // Schultern: oberer Teil einer Ellipse, im Ring abgeschnitten
    let inner = r - 0.061 * size;
    let mut pts = Vec::new();
    for i in 0..=24 {
        let a = std::f32::consts::PI * (1.0 + i as f32 / 24.0);
        let q = egui::pos2(c.x + a.cos() * 0.115 * size, c.y + 0.1575 * size + a.sin() * 0.1125 * size);
        if (q - c).length() <= inner { pts.push(q); }
    }
    if pts.len() > 2 { p.add(egui::Shape::convex_polygon(pts, w, Stroke::NONE)); }
    resp
}

pub(crate) fn draw_check(p: &egui::Painter, c: egui::Pos2, size: f32, color: Color32) {
    let k = size / 24.0;
    let pts = vec![c + egui::vec2(-5.0, 0.3) * k, c + egui::vec2(-1.6, 3.7) * k, c + egui::vec2(5.2, -3.6) * k];
    p.add(egui::Shape::line(pts, Stroke::new(2.2 * k.max(0.9), color)));
}

/// A perfectly round step marker: a check when done, otherwise the step number.
pub(crate) fn step_badge(ui: &mut egui::Ui, size: f32, done: bool, number: usize, fill: Color32, fg: Color32) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(size, size), egui::Sense::hover());
    let p = ui.painter();
    p.circle_filled(rect.center(), size / 2.0, fill);
    if done {
        draw_check(p, rect.center(), size, fg);
    } else {
        p.text(rect.center(), egui::Align2::CENTER_CENTER, number.to_string(), egui::FontId::new(size * 0.52, bold_family()), fg);
    }
    resp
}

pub(crate) fn pill(ui: &mut egui::Ui, text: RichText, fill: Color32) -> egui::Response {
    ui.add(egui::Button::new(text).fill(fill).stroke(Stroke::NONE).corner_radius(CornerRadius::same(10)).wrap_mode(egui::TextWrapMode::Extend).sense(egui::Sense::hover()).frame_when_inactive(true))
}

pub(crate) fn check_color(c: Check) -> Color32 {
    match c {
        Check::Bestaetigt => GREEN,
        Check::Ungeprueft => ORANGE,
        Check::Veraltet => RED,
    }
}

pub(crate) fn draft_color(s: DraftState) -> Color32 {
    match s {
        DraftState::Entwurf => ORANGE,
        DraftState::Freigegeben => ACCENT,
        DraftState::Exportiert => PURPLE,
        DraftState::Versendet => GREEN,
        DraftState::Verworfen => MUTED,
    }
}

pub(crate) fn primary(ui: &mut egui::Ui, text: &str) -> egui::Response {
    ui.add(egui::Button::new(RichText::new(text).color(Color32::WHITE).family(bold_family())).fill(ACCENT).stroke(Stroke::NONE))
}

pub(crate) fn big_primary(ui: &mut egui::Ui, text: &str) -> egui::Response {
    ui.add(
        egui::Button::new(RichText::new(text).color(Color32::WHITE).family(bold_family()).size(15.5))
            .fill(ACCENT)
            .stroke(Stroke::NONE)
            .min_size(egui::vec2(220.0, 40.0)),
    )
}

pub(crate) fn danger(ui: &mut egui::Ui, text: &str) -> egui::Response {
    ui.add(egui::Button::new(RichText::new(text).color(RED)).fill(RED.gamma_multiply(0.08)).stroke(Stroke::NONE))
}

/// Labeled single-line text field in a 2-column grid. Returns true if changed.
pub(crate) fn field(ui: &mut egui::Ui, label: &str, value: &mut String) -> bool {
    ui.label(RichText::new(label).color(MUTED));
    let r = ui.add(egui::TextEdit::singleline(value).desired_width(f32::INFINITY));
    ui.end_row();
    r.changed()
}

pub(crate) fn field_hint(ui: &mut egui::Ui, label: &str, value: &mut String, hint_text: &str, tip: &str) -> bool {
    ui.label(RichText::new(label).color(MUTED)).on_hover_text(tip);
    let r = ui.add(egui::TextEdit::singleline(value).hint_text(hint_text).desired_width(f32::INFINITY)).on_hover_text(tip);
    ui.end_row();
    r.changed()
}

pub(crate) fn open_folder(path: &std::path::Path) {
    let _ = std::fs::create_dir_all(path);
    #[cfg(target_os = "macos")]
    let _ = std::process::Command::new("open").arg(path).spawn();
    #[cfg(windows)]
    let _ = std::process::Command::new("explorer").arg(path).spawn();
    #[cfg(all(unix, not(target_os = "macos")))]
    let _ = std::process::Command::new("xdg-open").arg(path).spawn();
}

pub(crate) fn spinner_line(ui: &mut egui::Ui, text: &str, secs: f64) {
    ui.horizontal(|ui| {
        ui.add(egui::Spinner::new().color(ACCENT));
        ui.label(RichText::new(format!("{text} · {:.0} s", secs)).color(ACCENT));
    });
}

impl RecruiterApp {
    /// Context help box at the top of a page.
    pub(crate) fn guide(&mut self, ui: &mut egui::Ui, title: &str, text: &str, steps: &[&str]) {
        if self.db.settings.hide_help {
            return;
        }
        let mut hide = false;
        egui::Frame::new()
            .fill(ACCENT_SOFT)
            .stroke(Stroke::new(1.0, Color32::from_rgb(205, 216, 252)))
            .corner_radius(CornerRadius::same(12))
            .inner_margin(Margin::symmetric(18, 14))
            .show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                ui.horizontal(|ui| {
                    ui.label(RichText::new("💡").size(18.0));
                    ui.label(b(title).size(15.5).color(Color32::from_rgb(30, 50, 140)));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.small_button("Hilfe ausblenden").on_hover_text("Du kannst die Hilfe unten links jederzeit wieder einschalten.").clicked() {
                            hide = true;
                        }
                    });
                });
                ui.label(RichText::new(text).color(Color32::from_rgb(45, 55, 90)));
                if !steps.is_empty() {
                    ui.add_space(2.0);
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing = egui::vec2(8.0, 8.0);
                        for (i, s) in steps.iter().enumerate() {
                            let mut job = egui::text::LayoutJob::default();
                            job.append(&format!("{}  ", i + 1), 0.0, egui::TextFormat { font_id: egui::FontId::new(13.5, bold_family()), color: ACCENT, ..Default::default() });
                            job.append(s, 0.0, egui::TextFormat { font_id: egui::FontId::proportional(13.5), color: TEXT, ..Default::default() });
                            ui.add(egui::Button::new(job).fill(Color32::WHITE).stroke(Stroke::NONE).corner_radius(CornerRadius::same(8)).wrap_mode(egui::TextWrapMode::Extend).min_size(egui::vec2(0.0, 30.0)).sense(egui::Sense::hover()).frame_when_inactive(true));
                        }
                    });
                }
            });
        ui.add_space(10.0);
        if hide {
            self.db.settings.hide_help = true;
            self.changed();
        }
    }

    /// "Next step" footer button.
    pub(crate) fn next_footer(&mut self, ui: &mut egui::Ui, text: &str, target: Page) {
        ui.add_space(12.0);
        ui.horizontal(|ui| {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if primary(ui, &format!("{text}  →")).clicked() {
                    self.go(target);
                }
            });
        });
    }

    pub(crate) fn go(&mut self, p: Page) {
        self.page = p;
        if p == Page::Recherche {
            self.prompt = self.build_prompt(true);
        }
    }

    pub(crate) fn engine_badge(&mut self, ui: &mut egui::Ui, role: Role) {
        let p = self.role_provider(role);
        let ready = self.engine_ready(p);
        ui.horizontal(|ui| {
            ui.label(RichText::new(if role == Role::Research { "Engine für Recherche:" } else { "Engine für Texte:" }).color(MUTED));
            chip(ui, &self.role_label(role), if ready { GREEN } else { RED });
            if !ready {
                ui.label(RichText::new("nicht eingerichtet").color(RED));
            }
            if ui.link("ändern").on_hover_text("Engine und Modell wählst du unter Einstellungen → AI-Engines.").clicked() {
                self.set_tab = SetTab::Engines;
                self.page = Page::Einstellungen;
            }
        });
    }
}

// ---------------- the app ----------------

impl eframe::App for RecruiterApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.frames += 1;
        if let Some(path) = self.screenshot.clone() {
            ctx.request_repaint();
            if self.frames == 120 {
                ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(egui::ScreenshotCallback::new(move |img| {
                    let [w, h] = img.resolution();
                    let mut bytes = Vec::with_capacity(w * h * 4);
                    for p in img.pixels() {
                        bytes.extend_from_slice(&p.to_array());
                    }
                    if let Some(parent) = path.parent() {
                        let _ = std::fs::create_dir_all(parent);
                    }
                    let code = match image::RgbaImage::from_raw(w as u32, h as u32, bytes) {
                        Some(im) if im.save(&path).is_ok() => 0,
                        _ => 1,
                    };
                    std::process::exit(code);
                })));
            }
            if self.frames > 600 {
                std::process::exit(2);
            }
        }
        self.poll_jobs(&ctx);
        self.handle_dropped_files(&ctx);

        // below 1200 x 760 px the sidebar folds into an icon rail, so the work area keeps its room
        let compact = ctx.content_rect().width() < 1200.0 || ctx.content_rect().height() < 760.0;
        egui::Panel::left("nav")
            .exact_size(if compact { 76.0 } else { 250.0 })
            .resizable(false)
            .frame(egui::Frame::new().fill(NAV_BG).inner_margin(if compact { Margin::symmetric(10, 18) } else { Margin::symmetric(14, 18) }))
            .show(ui, |ui| if compact { self.nav_compact(ui) } else { self.nav(ui) });

        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(PAGE_BG).inner_margin(Margin { left: 28, right: 28, top: 20, bottom: 0 }))
            .show(ui, |ui| {
                self.top_bar(ui);
                ui.add_space(8.0);
                egui::ScrollArea::vertical().id_salt(("page", self.page as u8)).auto_shrink([false, false]).show(ui, |ui| {
                    ui.set_max_width(ui.available_width() - 4.0);
                    match self.page {
                        Page::Start => self.page_start(ui),
                        Page::Auftrag => self.page_auftrag(ui),
                        Page::Recherche => self.page_research(ui),
                        Page::Pruefen => self.page_check(ui),
                        Page::Anschreiben => self.page_drafts(ui),
                        Page::Nachhalten => self.page_followup(ui),
                        Page::Datenbank => self.page_database(ui),
                        Page::Datenschutz => self.page_privacy(ui),
                        Page::Einstellungen => self.page_settings(ui),
                        Page::Hilfe => self.page_help(ui),
                    }
                    ui.add_space(30.0);
                });
            });

        // drop overlay
        if ctx.input(|i| !i.raw.hovered_files.is_empty()) {
            egui::Area::new(egui::Id::unique("drop")).anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0)).show(&ctx, |ui| {
                egui::Frame::new().fill(NAV_BG).corner_radius(CornerRadius::same(14)).inner_margin(Margin::symmetric(30, 22)).show(ui, |ui| {
                    ui.label(b("📎 Loslassen, um die Dateien als Unterlagen zum aktuellen Auftrag hinzuzufügen").color(Color32::WHITE));
                });
            });
        }

        if let Some((msg, until, err)) = self.toast.clone() {
            let now = ctx.input(|i| i.time);
            if now > until {
                self.toast = None;
            } else {
                egui::Area::new(egui::Id::unique("toast")).anchor(egui::Align2::RIGHT_BOTTOM, egui::vec2(-24.0, -24.0)).show(&ctx, |ui| {
                    egui::Frame::new()
                        .fill(if err { RED } else { NAV_BG })
                        .corner_radius(CornerRadius::same(10))
                        .inner_margin(Margin::symmetric(16, 12))
                        .show(ui, |ui| {
                            ui.set_max_width(460.0);
                            ui.label(RichText::new(msg).color(Color32::WHITE));
                        });
                });
                ctx.request_repaint_after(std::time::Duration::from_millis(300));
            }
        }
        self.save_if_dirty();
    }
}

impl RecruiterApp {
    fn handle_dropped_files(&mut self, ctx: &egui::Context) {
        let dropped: Vec<PathBuf> = ctx.input(|i| i.raw.dropped_files.iter().map(|f| f.path().to_path_buf()).filter(|p| !p.as_os_str().is_empty()).collect());
        if dropped.is_empty() {
            return;
        }
        let Some(c) = self.db.campaigns.iter_mut().find(|c| c.id == self.campaign) else {
            self.notify_err(ctx, "Lege zuerst einen Auftrag an.");
            return;
        };
        let mut n = 0;
        for p in dropped {
            let s = p.display().to_string();
            if !c.attachments.contains(&s) {
                c.attachments.push(s);
                n += 1;
            }
        }
        self.changed();
        self.notify(ctx, format!("{n} Datei(en) als Unterlagen hinzugefügt"));
    }

    fn nav_compact(&mut self, ui: &mut egui::Ui) {
        ui.vertical_centered(|ui| {
            logo(ui, 36.0);
            ui.add_space(14.0);
            let mut go = None;
            let item = |ui: &mut egui::Ui, selected: bool, text: String, fg: Color32, bg: Color32, tip: &str| -> bool {
                let btn = egui::Button::new(b(text).size(15.0).color(if selected { Color32::WHITE } else { fg }))
                    .fill(if selected { ACCENT } else { bg })
                    .stroke(Stroke::NONE)
                    .corner_radius(CornerRadius::same(10))
                    .min_size(egui::vec2(48.0, 40.0));
                ui.add(btn).on_hover_text(tip).clicked()
            };
            if item(ui, self.page == Page::Start, "⌂".into(), NAV_TEXT, Color32::TRANSPARENT, "Start") {
                go = Some(Page::Start);
            }
            ui.add_space(8.0);
            let mut first_open = true;
            for (i, (p, title, sub)) in Page::STEPS.iter().enumerate() {
                let done = self.step_done(*p);
                let suggested = !done && first_open;
                if !done {
                    first_open = false;
                }
                let selected = self.page == *p;
                let (fg, bg) = if done {
                    (Color32::WHITE, GREEN)
                } else if selected {
                    (ACCENT, Color32::WHITE)
                } else if suggested {
                    (Color32::WHITE, ACCENT)
                } else {
                    (NAV_TEXT, Color32::from_rgb(40, 50, 75))
                };
                let (rect, resp) = ui.allocate_exact_size(egui::vec2(48.0, 40.0), egui::Sense::click());
                if selected || resp.hovered() {
                    ui.painter().rect_filled(rect, CornerRadius::same(10), if selected { ACCENT } else { Color32::from_rgb(30, 38, 60) });
                }
                let c = rect.center();
                ui.painter().circle_filled(c, 13.0, if selected && !done { Color32::WHITE } else { bg });
                if done {
                    draw_check(ui.painter(), c, 26.0, fg);
                } else {
                    ui.painter().text(c, egui::Align2::CENTER_CENTER, (i + 1).to_string(), egui::FontId::new(13.5, bold_family()), fg);
                }
                let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand).on_hover_text(format!("Schritt {} · {title}\n{sub}", i + 1));
                if resp.clicked() {
                    go = Some(*p);
                }
                ui.add_space(2.0);
            }
            ui.add_space(12.0);
            for (p, icon, label) in [(Page::Datenbank, "🗂", "Datenbank"), (Page::Datenschutz, "🔒", "Datenschutz"), (Page::Einstellungen, "⚙", "Einstellungen"), (Page::Hilfe, "❓", "Hilfe & Konzept")] {
                if item(ui, self.page == p, icon.into(), NAV_TEXT, Color32::TRANSPARENT, label) {
                    go = Some(p);
                }
            }
            if let Some(p) = go {
                self.go(p);
            }
        });
        ui.with_layout(egui::Layout::bottom_up(egui::Align::Center), |ui| {
            let p = self.role_provider(Role::Research);
            let ready = self.engine_ready(p);
            let busy = !self.jobs.is_empty();
            let txt = if busy { format!("{} arbeitet …", p.short()) } else if ready { format!("{} bereit", p.short()) } else { "Keine AI-Engine verbunden".into() };
            ui.label(RichText::new("●").size(16.0).color(if busy { Color32::from_rgb(120, 160, 255) } else if ready { Color32::from_rgb(60, 200, 130) } else { Color32::from_rgb(230, 90, 90) })).on_hover_text(txt);
        });
    }

    fn nav(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            logo(ui, 38.0);
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 1.0;
                ui.label(b("Recruiter Pro").size(17.0).color(Color32::WHITE));
                ui.label(RichText::new("für jede Branche, jedes Land").size(11.5).color(Color32::from_gray(140)));
            });
        });
        ui.add_space(16.0);
        self.nav_item(ui, Page::Start, "⌂", "Start");
        ui.add_space(12.0);

        ui.label(RichText::new("AKTUELLER AUFTRAG").size(11.0).color(Color32::from_gray(120)));
        let names: Vec<(u64, String)> = self.db.campaigns.iter().map(|c| (c.id, c.name.clone())).collect();
        let cur = names.iter().find(|(id, _)| *id == self.campaign).map(|x| x.1.clone()).unwrap_or_else(|| "kein Auftrag".into());
        let before = self.campaign;
        ui.horizontal(|ui| {
            egui::ComboBox::from_id_salt("nav_campaign").selected_text(RichText::new(if cur.chars().count() > 22 { format!("{}…", cur.chars().take(21).collect::<String>()) } else { cur.clone() }).size(13.0)).width(172.0).show_ui(ui, |ui| {
                for (id, n) in &names {
                    ui.selectable_value(&mut self.campaign, *id, n);
                }
            });
            if ui.add(egui::Button::new(RichText::new("+").color(Color32::WHITE).size(16.0)).fill(Color32::from_rgb(40, 50, 75))).on_hover_text("Neuen Auftrag anlegen").clicked() {
                self.new_campaign();
            }
        });
        if before != self.campaign {
            self.review.clear();
            self.region.clear();
            self.prompt = self.build_prompt(true);
        }
        ui.add_space(6.0);
        let mut first_open = true;
        for (i, (p, title, sub)) in Page::STEPS.iter().enumerate() {
            let done = self.step_done(*p);
            let selected = self.page == *p;
            let suggested = !done && first_open;
            if !done {
                first_open = false;
            }
            let fill = if selected { ACCENT } else { Color32::TRANSPARENT };
            let resp = egui::Frame::new()
                .fill(fill)
                .corner_radius(CornerRadius::same(9))
                .inner_margin(Margin::symmetric(8, 6))
                .show(ui, |ui| {
                    ui.set_width(206.0);
                    ui.horizontal(|ui| {
                        let (fg, bg) = if done {
                            (Color32::WHITE, GREEN)
                        } else if selected {
                            (ACCENT, Color32::WHITE)
                        } else if suggested {
                            (Color32::WHITE, ACCENT)
                        } else {
                            (NAV_TEXT, Color32::from_rgb(40, 50, 75))
                        };
                        step_badge(ui, 24.0, done, i + 1, bg, fg);
                        ui.add_space(2.0);
                        ui.vertical(|ui| {
                            ui.spacing_mut().item_spacing.y = 0.0;
                            ui.label(b(*title).size(14.0).color(if selected { Color32::WHITE } else { Color32::from_gray(225) }));
                            ui.label(RichText::new(*sub).size(11.5).color(if selected { Color32::from_gray(225) } else { Color32::from_gray(130) }));
                        });
                    });
                })
                .response
                .interact(egui::Sense::click())
                .on_hover_cursor(egui::CursorIcon::PointingHand);
            if resp.clicked() {
                self.go(*p);
            }
        }
        ui.add_space(14.0);
        ui.label(RichText::new("DATEN & EINSTELLUNGEN").size(11.0).color(Color32::from_gray(120)));
        self.nav_item(ui, Page::Datenbank, "🗂", "Datenbank");
        self.nav_item(ui, Page::Datenschutz, "🔒", "Datenschutz");
        self.nav_item(ui, Page::Einstellungen, "⚙", "Einstellungen");
        self.nav_item(ui, Page::Hilfe, "❓", "Hilfe & Konzept");

        ui.with_layout(egui::Layout::bottom_up(egui::Align::Min), |ui| {
            let mut show = !self.db.settings.hide_help;
            if ui.checkbox(&mut show, RichText::new("Hilfetexte anzeigen").color(NAV_TEXT).size(12.5)).changed() {
                self.db.settings.hide_help = !show;
                self.changed();
            }
            let p = self.role_provider(Role::Research);
            let ready = self.engine_ready(p);
            let busy = !self.jobs.is_empty();
            ui.horizontal(|ui| {
                ui.label(RichText::new("●").color(if busy { Color32::from_rgb(120, 160, 255) } else if ready { Color32::from_rgb(60, 200, 130) } else { Color32::from_rgb(230, 90, 90) }));
                let txt = if busy {
                    format!("{} arbeitet …", p.short())
                } else if ready {
                    format!("{} bereit", p.short())
                } else {
                    "Keine AI-Engine verbunden".into()
                };
                ui.label(RichText::new(txt).size(12.5).color(NAV_TEXT));
            });
            ui.label(RichText::new("Lokal gespeichert.\nNichts wird ohne Freigabe versendet.").size(11.0).color(Color32::from_gray(115)));
        });
    }

    fn nav_item(&mut self, ui: &mut egui::Ui, p: Page, icon: &str, label: &str) {
        let selected = self.page == p;
        let text = RichText::new(format!("{icon}   {label}")).color(if selected { Color32::WHITE } else { NAV_TEXT }).size(14.0);
        let btn = egui::Button::new(text).fill(if selected { ACCENT } else { Color32::TRANSPARENT }).stroke(Stroke::NONE).min_size(egui::vec2(222.0, 32.0));
        if ui.add(btn).clicked() {
            self.go(p);
        }
    }

    fn top_bar(&mut self, ui: &mut egui::Ui) {
        ui.horizontal_wrapped(|ui| {
            ui.heading(self.page.title());
            if let Some(c) = self.current_campaign() {
                if Page::STEPS.iter().any(|s| s.0 == self.page) {
                    ui.label(RichText::new(format!("·  {}", c.name)).color(MUTED).size(15.0));
                }
            }
        });
        if self.sample_mode {
            ui.add_space(4.0);
            egui::Frame::new()
                .fill(Color32::from_rgb(255, 247, 228))
                .stroke(Stroke::new(1.0, Color32::from_rgb(240, 216, 165)))
                .corner_radius(CornerRadius::same(8))
                .inner_margin(Margin::symmetric(12, 6))
                .show(ui, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        ui.label(RichText::new("Du siehst Beispieldaten (frei erfunden), damit du alles gefahrlos ausprobieren kannst.").color(Color32::from_rgb(130, 85, 10)));
                        if ui.link("Mit leerer Datenbank starten").clicked() {
                            self.set_tab = SetTab::Sender;
                            self.page = Page::Einstellungen;
                        }
                    });
                });
        }
    }

    pub(crate) fn new_campaign(&mut self) {
        let id = self.db.new_id();
        let template_id = self.db.templates.first().map(|p| p.id).unwrap_or(0);
        self.db.campaigns.push(Campaign { id, name: format!("Auftrag {}", self.db.campaigns.len() + 1), profile_id: 0, template_id, active: true, created: today(), ..Default::default() });
        self.campaign = id;
        self.review.clear();
        self.region.clear();
        self.page = Page::Auftrag;
        self.changed();
    }
}
