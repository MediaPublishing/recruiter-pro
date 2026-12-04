//! Reference pages: database, privacy, settings (engines) and help.
use crate::ai::Provider;
use crate::app::*;
use crate::flow::{format_tokens, profile_form};
use crate::model::*;
use crate::sample;
use eframe::egui::{self, Color32, CornerRadius, Margin, RichText, Stroke};

fn tab_button<T: PartialEq + Copy>(ui: &mut egui::Ui, cur: &mut T, v: T, label: &str) {
    let on = *cur == v;
    let btn = egui::Button::new(RichText::new(label).color(if on { Color32::WHITE } else { TEXT }).family(if on { bold_family() } else { egui::FontFamily::Proportional }))
        .fill(if on { ACCENT } else { Color32::WHITE })
        .stroke(Stroke::new(1.0, if on { ACCENT } else { BORDER }))
        .corner_radius(CornerRadius::same(8))
        .min_size(egui::vec2(0.0, 32.0));
    if ui.add(btn).clicked() {
        *cur = v;
    }
}

impl RecruiterApp {
    // ======================= DATENBANK =======================

    pub(crate) fn page_database(&mut self, ui: &mut egui::Ui) {
        self.guide(
            ui,
            "Alles an einem Ort",
            "Hier liegen alle Organisationen, Ansprechpartner und Stellen aus allen Aufträgen. Normalerweise brauchst du diese Seite nicht: Die Schritte links füllen sie automatisch. Nutze sie zum Nachschlagen, Korrigieren oder für eine Datenschutz-Auskunft.",
            &[],
        );
        ui.horizontal(|ui| {
            tab_button(ui, &mut self.db_tab, DbTab::Contacts, &format!("Ansprechpartner ({})", self.db.contacts.len()));
            tab_button(ui, &mut self.db_tab, DbTab::Orgs, &format!("Organisationen ({})", self.db.orgs.len()));
            tab_button(ui, &mut self.db_tab, DbTab::Jobs, &format!("Stellen ({})", self.db.jobs.len()));
            ui.add_space(16.0);
            ui.add(egui::TextEdit::singleline(&mut self.search).hint_text("🔍 Suchen …").desired_width(220.0));
            if self.db_tab != DbTab::Jobs {
                egui::ComboBox::from_id_salt("chk_filter")
                    .selected_text(self.check_filter.map(|c| c.label()).unwrap_or("alle Prüfstatus"))
                    .show_ui(ui, |ui| {
                        ui.selectable_value(&mut self.check_filter, None, "alle Prüfstatus");
                        for c in Check::ALL {
                            ui.selectable_value(&mut self.check_filter, Some(c), c.label());
                        }
                    });
            }
        });
        ui.add_space(8.0);
        match self.db_tab {
            DbTab::Orgs => self.db_orgs(ui),
            DbTab::Contacts => self.db_contacts(ui),
            DbTab::Jobs => self.db_jobs(ui),
        }
    }

    fn db_orgs(&mut self, ui: &mut egui::Ui) {
        let q = normalize(&self.search);
        let cid = self.campaign;
        let mut add = false;
        let mut add_contact = None;
        let mut open_contact = None;
        ui.columns(2, |cols| {
            card(&mut cols[0], |ui| {
                egui::Grid::new("orgs").num_columns(4).striped(true).spacing([10.0, 6.0]).show(ui, |ui| {
                    for h in ["Organisation", "Ort", "Status", "CRM"] {
                        ui.label(RichText::new(h).color(MUTED).size(13.0));
                    }
                    ui.end_row();
                    for o in &self.db.orgs {
                        if !q.is_empty() && !normalize(&format!("{} {} {}", o.name, o.city, o.region)).contains(&q) {
                            continue;
                        }
                        if self.check_filter.is_some_and(|c| c != o.check) {
                            continue;
                        }
                        if ui.selectable_label(self.sel_org == o.id, &o.name).clicked() {
                            self.sel_org = o.id;
                        }
                        ui.label(RichText::new(&o.city).size(13.0));
                        chip(ui, o.check.label(), check_color(o.check));
                        ui.label(if o.crm_id.is_empty() { RichText::new("neu").color(ORANGE) } else { RichText::new("✔").color(GREEN) }).on_hover_text(if o.crm_id.is_empty() { "Noch nicht im CRM" } else { "Im CRM vorhanden" });
                        ui.end_row();
                    }
                });
                ui.add_space(6.0);
                if primary(ui, "+ Organisation").clicked() {
                    add = true;
                }
            });
            if let Some(i) = self.db.orgs.iter().position(|o| o.id == self.sel_org) {
                let mut ch = false;
                let org_id = self.db.orgs[i].id;
                card(&mut cols[1], |ui| {
                    let o = &mut self.db.orgs[i];
                    egui::Grid::new("org_form").num_columns(2).spacing([12.0, 7.0]).show(ui, |ui| {
                        ch |= field(ui, "Name", &mut o.name);
                        ch |= field(ui, "Typ", &mut o.org_type);
                        ch |= field(ui, "Abteilung", &mut o.department);
                        ch |= field(ui, "Ort", &mut o.city);
                        ch |= field(ui, "Region", &mut o.region);
                        ch |= field(ui, "Land", &mut o.country);
                        ch |= field(ui, "Website", &mut o.website);
                        ch |= field(ui, "Telefon Zentrale", &mut o.phone);
                        ch |= field_hint(ui, "Quelle", &mut o.source, "https://…", "Wo stehen diese Angaben? Wichtig für spätere Prüfung und Auskunft.");
                        ch |= field_hint(ui, "CRM-ID", &mut o.crm_id, "", "Wird beim CRM-Abgleich automatisch gesetzt.");
                        ui.label(RichText::new("Prüfstatus").color(MUTED));
                        ui.horizontal(|ui| {
                            for c in Check::ALL {
                                if ui.selectable_value(&mut o.check, c, c.label()).changed() {
                                    o.verified_on = today();
                                    ch = true;
                                }
                            }
                        });
                        ui.end_row();
                        ui.label(RichText::new("zuletzt geprüft").color(MUTED));
                        ui.label(if o.verified_on.is_empty() { "nie".to_string() } else { o.verified_on.clone() });
                        ui.end_row();
                        ui.label(RichText::new("Notizen").color(MUTED));
                        ch |= ui.add(egui::TextEdit::multiline(&mut o.notes).desired_rows(2).desired_width(f32::INFINITY)).changed();
                        ui.end_row();
                    });
                    ui.separator();
                    section(ui, "Ansprechpartner");
                    for c in self.db.contacts.iter().filter(|c| c.org_id == org_id) {
                        ui.horizontal(|ui| {
                            if ui.link(c.full_name()).clicked() {
                                open_contact = Some(c.id);
                            }
                            ui.label(RichText::new(&c.role).color(MUTED));
                            chip(ui, c.check.label(), check_color(c.check));
                        });
                    }
                    if ui.button("+ Ansprechpartner").clicked() {
                        add_contact = Some(org_id);
                    }
                    ui.separator();
                    section(ui, "Stellen");
                    let mut any = false;
                    for j in self.db.jobs.iter().filter(|j| j.org_id == org_id) {
                        any = true;
                        ui.horizontal(|ui| {
                            if j.url.starts_with("http") {
                                ui.hyperlink_to(&j.title, &j.url);
                            } else {
                                ui.label(&j.title);
                            }
                            chip(ui, if j.active { "aktiv" } else { "abgelaufen" }, if j.active { GREEN } else { MUTED });
                        });
                    }
                    if !any {
                        hint(ui, "Keine Stellen erfasst.");
                    }
                });
                if ch {
                    self.changed();
                }
            } else {
                card(&mut cols[1], |ui| hint(ui, "Wähle links eine Organisation aus."));
            }
        });
        if add {
            let id = self.db.new_id();
            let p = self.current_profile();
            self.db.orgs.push(Organization { id, name: "Neue Organisation".into(), org_type: p.org_type, department: p.specialization, country: p.country, campaign_ids: if cid == 0 { vec![] } else { vec![cid] }, ..Default::default() });
            self.sel_org = id;
            self.changed();
        }
        if let Some(org_id) = add_contact {
            let id = self.db.new_id();
            let regime = self.current_profile().privacy_regime;
            self.db.contacts.push(Contact { id, org_id, role: "Neuer Kontakt".into(), created: today(), legal_basis: format!("Berechtigtes Interesse, dienstliche Kontaktdaten ({regime})"), ..Default::default() });
            open_contact = Some(id);
            self.changed();
        }
        if let Some(c) = open_contact {
            self.sel_contact = c;
            self.db_tab = DbTab::Contacts;
        }
    }

    fn db_contacts(&mut self, ui: &mut egui::Ui) {
        let q = normalize(&self.search);
        let ctx = ui.ctx().clone();
        let mut erase = None;
        let mut export = None;
        let mut add_note = None;
        let mut add_fu = None;
        ui.columns(2, |cols| {
            card(&mut cols[0], |ui| {
                egui::Grid::new("contacts").num_columns(2).striped(true).spacing([10.0, 6.0]).show(ui, |ui| {
                    for h in ["Name", "Status"] {
                        ui.label(RichText::new(h).color(MUTED).size(13.0));
                    }
                    ui.end_row();
                    for c in &self.db.contacts {
                        let org = self.db.org_name(c.org_id);
                        if !q.is_empty() && !normalize(&format!("{} {} {} {}", c.full_name(), c.role, org, c.email)).contains(&q) {
                            continue;
                        }
                        if self.check_filter.is_some_and(|x| x != c.check) {
                            continue;
                        }
                        ui.vertical(|ui| {
                            ui.set_min_width(240.0);
                            ui.spacing_mut().item_spacing.y = 0.0;
                            if ui.selectable_label(self.sel_contact == c.id, c.full_name()).clicked() {
                                self.sel_contact = c.id;
                            }
                            ui.label(RichText::new(format!("{} · {org}", c.role)).size(12.0).color(MUTED));
                        });
                        chip(ui, c.check.label(), check_color(c.check));
                        ui.end_row();
                    }
                });
                if self.db.contacts.is_empty() {
                    hint(ui, "Noch keine Kontakte. Sie entstehen in Schritt 2 (Recherche).");
                }
            });
            if let Some(i) = self.db.contacts.iter().position(|c| c.id == self.sel_contact) {
                let mut ch = false;
                let cid = self.db.contacts[i].id;
                let orgs: Vec<(u64, String)> = self.db.orgs.iter().map(|o| (o.id, o.name.clone())).collect();
                let blocked = self.db.is_blocked(&self.db.contacts[i].email);
                card(&mut cols[1], |ui| {
                    if blocked {
                        ui.label(b("⛔ Diese Adresse steht auf der Sperrliste (Widerspruch).").color(RED));
                    }
                    let c = &mut self.db.contacts[i];
                    egui::Grid::new("contact_form").num_columns(2).spacing([12.0, 7.0]).show(ui, |ui| {
                        ui.label(RichText::new("Organisation").color(MUTED));
                        let cur = orgs.iter().find(|o| o.0 == c.org_id).map(|o| o.1.clone()).unwrap_or_default();
                        egui::ComboBox::from_id_salt("c_org").selected_text(cur).width(260.0).show_ui(ui, |ui| {
                            for (id, n) in &orgs {
                                ch |= ui.selectable_value(&mut c.org_id, *id, n).changed();
                            }
                        });
                        ui.end_row();
                        ch |= field(ui, "Titel", &mut c.title);
                        ch |= field(ui, "Vorname", &mut c.first_name);
                        ch |= field(ui, "Nachname", &mut c.last_name);
                        ui.label(RichText::new("Anrede").color(MUTED)).on_hover_text("Bestimmt „Sehr geehrte Frau …“ bzw. „Sehr geehrter Herr …“. Neutral verwendet den vollen Namen.");
                        ui.horizontal(|ui| {
                            ch |= ui.selectable_value(&mut c.gender, "f".to_string(), "Frau").changed();
                            ch |= ui.selectable_value(&mut c.gender, "m".to_string(), "Herr").changed();
                            ch |= ui.selectable_value(&mut c.gender, String::new(), "neutral").changed();
                        });
                        ui.end_row();
                        ch |= field(ui, "Funktion", &mut c.role);
                        ch |= field(ui, "Dienstl. E-Mail", &mut c.email);
                        ch |= field(ui, "Telefon", &mut c.phone);
                        ch |= field(ui, "Quelle", &mut c.source);
                        ch |= field_hint(ui, "Rechtsgrundlage", &mut c.legal_basis, "", "Warum du diese Daten verarbeiten darfst. Wird bei einer Auskunft mit ausgegeben.");
                        ui.label(RichText::new("Prüfstatus").color(MUTED));
                        ui.horizontal(|ui| {
                            for s in Check::ALL {
                                if ui.selectable_value(&mut c.check, s, s.label()).changed() {
                                    c.verified_on = today();
                                    ch = true;
                                }
                            }
                        });
                        ui.end_row();
                        ui.label(RichText::new("zuletzt geprüft").color(MUTED));
                        ui.label(if c.verified_on.is_empty() { "nie".into() } else { c.verified_on.clone() });
                        ui.end_row();
                    });
                    ui.separator();
                    section(ui, "Verlauf");
                    let mut acts: Vec<&Activity> = self.db.activities.iter().filter(|a| a.contact_id == cid).collect();
                    acts.sort_by(|a, b| b.date.cmp(&a.date));
                    if acts.is_empty() {
                        hint(ui, "Noch keine Kontaktaufnahme dokumentiert.");
                    }
                    for a in acts {
                        ui.horizontal_wrapped(|ui| {
                            ui.label(RichText::new(&a.date).color(MUTED));
                            ui.label(b(&a.kind));
                            ui.label(&a.note);
                        });
                    }
                    ui.horizontal(|ui| {
                        ui.add(egui::TextEdit::singleline(&mut self.note_text).hint_text("Notiz, z. B. Telefonat mit Sekretariat").desired_width(260.0));
                        if ui.button("Notiz speichern").clicked() && !self.note_text.trim().is_empty() {
                            add_note = Some(cid);
                        }
                    });
                    ui.horizontal(|ui| {
                        ui.label("Wiedervorlage in");
                        ui.add(egui::DragValue::new(&mut self.followup_days).range(0..=180));
                        ui.label("Tagen");
                        if ui.button("anlegen").clicked() {
                            add_fu = Some(cid);
                        }
                    });
                    ui.separator();
                    section(ui, "Datenschutz");
                    ui.horizontal_wrapped(|ui| {
                        if ui.button("Auskunft exportieren").on_hover_text("Alle gespeicherten Daten zu dieser Person als Datei (Auskunftsrecht).").clicked() {
                            export = Some(cid);
                        }
                        if ui.button(RichText::new("Löschen").color(RED)).clicked() {
                            erase = Some((cid, false));
                        }
                        if ui.button(RichText::new("Widerspruch: löschen + sperren").color(RED)).on_hover_text("Löscht die Person und verhindert, dass ihre Adresse erneut importiert oder angeschrieben wird.").clicked() {
                            erase = Some((cid, true));
                        }
                    });
                });
                if ch {
                    self.changed();
                }
            } else {
                card(&mut cols[1], |ui| hint(ui, "Wähle links einen Ansprechpartner aus."));
            }
        });
        if let Some(cid) = add_note {
            let org_id = self.db.contact(cid).map(|c| c.org_id).unwrap_or(0);
            let id = self.db.new_id();
            self.db.activities.push(Activity { id, contact_id: cid, org_id, campaign_id: self.campaign, date: today(), kind: "Notiz".into(), note: std::mem::take(&mut self.note_text) });
            self.changed();
        }
        if let Some(cid) = add_fu {
            let id = self.db.new_id();
            self.db.followups.push(FollowUp { id, contact_id: cid, campaign_id: self.campaign, due: add_days(&today(), self.followup_days), note: "Nachfassen".into(), done: false });
            self.notify(&ctx, "Wiedervorlage angelegt");
            self.changed();
        }
        if let Some(cid) = export {
            self.export_subject_access(&ctx, cid);
        }
        if let Some((cid, block)) = erase {
            self.db.erase_contact(cid, block);
            self.sel_contact = self.db.contacts.first().map(|c| c.id).unwrap_or(0);
            self.notify(&ctx, if block { "Kontakt gelöscht und gesperrt" } else { "Kontakt gelöscht" });
            self.changed();
        }
    }

    fn export_subject_access(&mut self, ctx: &egui::Context, cid: u64) {
        let Some(c) = self.db.contact(cid).cloned() else { return };
        let data = serde_json::json!({
            "auskunft_erstellt": today(),
            "kontakt": c,
            "organisation": self.db.org(c.org_id),
            "aktivitaeten": self.db.activities.iter().filter(|a| a.contact_id == cid).collect::<Vec<_>>(),
            "anschreiben": self.db.drafts.iter().filter(|d| d.contact_id == cid).collect::<Vec<_>>(),
            "wiedervorlagen": self.db.followups.iter().filter(|d| d.contact_id == cid).collect::<Vec<_>>(),
            "rueckmeldungen": self.db.replies.iter().filter(|d| d.contact_id == cid).collect::<Vec<_>>(),
        });
        let dir = data_dir().join("Auskunft");
        let _ = std::fs::create_dir_all(&dir);
        let path = dir.join(format!("{}_{}.json", safe_file_name(&c.full_name()), today()));
        match std::fs::write(&path, serde_json::to_string_pretty(&data).unwrap_or_default()) {
            Ok(_) => {
                self.db.privacy_log.push(format!("{}: Auskunft für Kontakt #{cid} exportiert", today()));
                self.changed();
                open_folder(&dir);
                self.notify(ctx, "Auskunft gespeichert");
            }
            Err(e) => self.notify_err(ctx, format!("Fehler: {e}")),
        }
    }

    fn db_jobs(&mut self, ui: &mut egui::Ui) {
        let mut ch = false;
        let mut add = false;
        let q = normalize(&self.search);
        card(ui, |ui| {
            hint(ui, "Offene Stellen je Organisation. Anschreiben können sich mit dem Platzhalter {{stelle}} direkt darauf beziehen.");
            let names: Vec<(u64, String)> = self.db.orgs.iter().map(|o| (o.id, o.name.clone())).collect();
            egui::Grid::new("jobs").num_columns(5).striped(true).spacing([12.0, 6.0]).show(ui, |ui| {
                for h in ["Stelle", "Organisation", "gefunden", "Link", "aktiv"] {
                    ui.label(RichText::new(h).color(MUTED).size(13.0));
                }
                ui.end_row();
                for j in self.db.jobs.iter_mut() {
                    let org = names.iter().find(|n| n.0 == j.org_id).map(|n| n.1.clone()).unwrap_or_default();
                    if !q.is_empty() && !normalize(&format!("{} {}", j.title, org)).contains(&q) {
                        continue;
                    }
                    ch |= ui.add(egui::TextEdit::singleline(&mut j.title).desired_width(300.0)).changed();
                    ui.label(org);
                    ui.label(RichText::new(&j.found_on).color(MUTED));
                    ch |= ui.add(egui::TextEdit::singleline(&mut j.url).desired_width(240.0)).changed();
                    ch |= ui.checkbox(&mut j.active, "").changed();
                    ui.end_row();
                }
            });
            ui.add_space(6.0);
            let org = self.db.org_name(self.sel_org);
            if ui.add_enabled(self.sel_org != 0, egui::Button::new(format!("+ Stelle für {}", if org.is_empty() { "…".to_string() } else { org }))).on_hover_text("Bezieht sich auf die zuletzt ausgewählte Organisation.").clicked() {
                add = true;
            }
        });
        if add && self.sel_org != 0 {
            let id = self.db.new_id();
            self.db.jobs.push(crate::model::Job { id, org_id: self.sel_org, title: "Neue Stelle".into(), found_on: today(), active: true, ..Default::default() });
            ch = true;
        }
        if ch {
            self.changed();
        }
    }

    // ======================= DATENSCHUTZ =======================

    pub(crate) fn page_privacy(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        self.guide(
            ui,
            "Datenschutz ohne Kopfzerbrechen",
            "Du speicherst Namen und dienstliche Kontaktdaten. Die App hilft mit Löschfristen, Sperrliste, Auskunft und Protokoll. Kläre Rechtsgrundlage und Regeln zur Kaltansprache (in Deutschland neben der DSGVO auch das UWG) einmal mit deiner Datenschutzberatung. Die App ersetzt keine Rechtsberatung.",
            &[],
        );
        let t = today();
        let mut erase = None;
        let mut unblock = None;
        let replied: Vec<u64> = self.db.replies.iter().map(|r| r.contact_id).collect();
        let expired: Vec<(u64, String, i64)> = self
            .db
            .contacts
            .iter()
            .filter_map(|c| {
                let days = self.db.orgs.iter().find(|o| o.id == c.org_id).and_then(|o| o.campaign_ids.first()).and_then(|cid| self.db.campaign(*cid)).and_then(|cp| self.db.profile(cp.profile_id)).map(|p| p.retention_days).unwrap_or(365);
                let age = days_between(&c.created, &t)?;
                (age > days && !replied.contains(&c.id)).then(|| (c.id, c.full_name(), age))
            })
            .collect();
        ui.columns(2, |cols| {
            card(&mut cols[0], |ui| {
                section(ui, &format!("Löschfrist abgelaufen ({})", expired.len()));
                hint(ui, "Kontakte ohne Rückmeldung, deren Löschfrist laut Zielgruppe überschritten ist.");
                if expired.is_empty() {
                    ui.label(RichText::new("✔ Nichts zu löschen.").color(GREEN));
                }
                for (id, name, age) in &expired {
                    ui.horizontal(|ui| {
                        ui.label(name);
                        ui.label(RichText::new(format!("seit {age} Tagen gespeichert")).color(MUTED));
                        if ui.button(RichText::new("Löschen").color(RED)).clicked() {
                            erase = Some(*id);
                        }
                    });
                }
                ui.separator();
                section(ui, "Regeln je Zielgruppe");
                for p in &self.db.profiles {
                    ui.horizontal_wrapped(|ui| {
                        ui.label(b(&p.name));
                        ui.label(RichText::new(format!("{}, Löschfrist {} Tage", p.privacy_regime, p.retention_days)).color(MUTED));
                    });
                }
                ui.separator();
                section(ui, "Was die AI-Engines sehen");
                hint(ui, "Bei Recherche und Prüfung gehen nur Organisationsnamen, Funktionen und dienstliche Kontaktdaten an die gewählte Engine, beim Personalisieren zusätzlich der Entwurfstext. Lebensläufe und Anhänge verlassen deinen Computer nie. Für maximale Kontrolle kannst du eine eigene, lokale Engine einbinden.");
            });
            card(&mut cols[1], |ui| {
                section(ui, &format!("Sperrliste ({})", self.db.blocklist.len()));
                hint(ui, "Adressen auf der Sperrliste werden bei Recherchen übersprungen und bekommen keine Anschreiben.");
                for (i, bl) in self.db.blocklist.iter().enumerate() {
                    ui.horizontal(|ui| {
                        ui.label(bl);
                        if ui.small_button("entfernen").clicked() {
                            unblock = Some(i);
                        }
                    });
                }
                ui.horizontal(|ui| {
                    ui.add(egui::TextEdit::singleline(&mut self.block_input).hint_text("adresse@beispiel.example").desired_width(220.0));
                    if ui.button("Sperren").clicked() && self.block_input.contains('@') {
                        let a = self.block_input.trim().to_lowercase();
                        self.db.blocklist.push(a);
                        self.block_input.clear();
                        self.changed();
                    }
                });
                ui.separator();
                section(ui, "Protokoll");
                if self.db.privacy_log.is_empty() {
                    hint(ui, "Noch keine Einträge. Löschungen, Auskünfte und Widersprüche erscheinen hier.");
                }
                for l in self.db.privacy_log.iter().rev().take(20) {
                    ui.label(RichText::new(l).size(12.5));
                }
            });
        });
        if let Some(id) = erase {
            self.db.erase_contact(id, false);
            self.notify(&ctx, "Gelöscht");
            self.changed();
        }
        if let Some(i) = unblock {
            self.db.blocklist.remove(i);
            self.changed();
        }
    }

    // ======================= EINSTELLUNGEN =======================

    pub(crate) fn page_settings(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            tab_button(ui, &mut self.set_tab, SetTab::Engines, "AI-Engines");
            tab_button(ui, &mut self.set_tab, SetTab::Profiles, "Zielgruppen");
            tab_button(ui, &mut self.set_tab, SetTab::Templates, "Vorlagen");
            tab_button(ui, &mut self.set_tab, SetTab::Sender, "Absender & Daten");
        });
        ui.add_space(10.0);
        match self.set_tab {
            SetTab::Engines => self.settings_engines(ui),
            SetTab::Profiles => self.settings_profiles(ui),
            SetTab::Templates => self.settings_templates(ui),
            SetTab::Sender => self.settings_sender(ui),
        }
    }

    fn settings_engines(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        self.guide(
            ui,
            "Welche AI soll für dich arbeiten?",
            "Eine Engine ist der AI-Dienst, den die App im Hintergrund nutzt. Du brauchst dafür einen API-Schlüssel beim Anbieter (nicht dasselbe wie ein Chat-Abo). Du kannst für Recherche und Schreiben unterschiedliche Engines wählen, z. B. Perplexity für die Websuche und Claude für die Texte.",
            &["Anbieter wählen und „Schlüssel holen“", "Schlüssel einfügen und testen", "Oben festlegen, wer recherchiert und wer schreibt"],
        );
        let mut ch = false;
        let ready: Vec<Provider> = Provider::ALL.iter().copied().filter(|p| self.engine_ready(*p)).collect();
        card(ui, |ui| {
            section(ui, "Aufgaben verteilen");
            egui::Grid::new("roles").num_columns(2).spacing([14.0, 10.0]).show(ui, |ui| {
                for (role, label, tip) in [
                    (Role::Research, "🔍 Recherche & Prüfung", "Braucht Websuche. Geeignet: Claude, ChatGPT, Gemini, Perplexity."),
                    (Role::Writing, "✍ Schreiben & Einordnen", "Zielgruppen erstellen, Anschreiben personalisieren, Antworten einordnen. Jede Engine eignet sich."),
                ] {
                    ui.label(b(label)).on_hover_text(tip);
                    let cur = self.role_provider(role);
                    let s = &mut self.db.settings;
                    let target = match role {
                        Role::Research => &mut s.research_engine,
                        Role::Writing => &mut s.writing_engine,
                    };
                    egui::ComboBox::from_id_salt(("role", role == Role::Research)).selected_text(cur.label()).width(240.0).show_ui(ui, |ui| {
                        for p in Provider::ALL {
                            if role == Role::Research && !p.web_search() {
                                continue;
                            }
                            let mark = if ready.contains(&p) { "  ✔" } else { "" };
                            ch |= ui.selectable_value(target, p, format!("{}{mark}", p.label())).changed();
                        }
                    });
                    ui.end_row();
                }
            });
            hint(ui, "Recherche braucht Websuche (Claude, ChatGPT, Gemini oder Perplexity). Fürs Schreiben eignet sich jede Engine, auch eine eigene.");
            ui.add_space(4.0);
            let used = self.db.settings.used_tokens;
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new("Verbrauch bisher:").color(MUTED));
                ui.label(b(format_tokens(used)));
                ui.label(RichText::new("· Warnung ab").color(MUTED));
                let mut k = (self.db.settings.ai_budget_tokens / 1000) as u32;
                if ui.add(egui::DragValue::new(&mut k).range(0..=100_000).suffix(" Tsd. Tokens")).on_hover_text("0 = keine Warnung. Eine Recherche mit 15 Organisationen braucht grob 30 bis 120 Tsd. Tokens.").changed() {
                    self.db.settings.ai_budget_tokens = k as u64 * 1000;
                    ch = true;
                }
                if ui.small_button("Zähler zurücksetzen").clicked() {
                    self.db.settings.used_tokens = 0;
                    ch = true;
                }
            });
        });
        ui.add_space(10.0);

        let now = ctx.input(|i| i.time);
        let mut test = None;
        let mut models = None;
        let mut keys_changed = false;
        let cols_n = 2;
        let providers = Provider::ALL;
        for row in providers.chunks(cols_n) {
            ui.columns(cols_n, |cols| {
                for (ci, p) in row.iter().copied().enumerate() {
                    let ui = &mut cols[ci];
                    let is_ready = self.engine_ready(p);
                    let status = self.engine_status.get(&p).cloned();
                    let testing = self.job_elapsed(JobKind::Test(p), now);
                    let loading = self.busy(JobKind::Models(p));
                    let fetched = self.model_lists.get(&p).cloned().unwrap_or_default();
                    let from_env = self.keys.from_env(p);
                    let roles: Vec<&str> = [(Role::Research, "Recherche"), (Role::Writing, "Schreiben")].iter().filter(|(r, _)| self.role_provider(*r) == p).map(|(_, l)| *l).collect();
                    card(ui, |ui| {
                        ui.horizontal_wrapped(|ui| {
                            ui.label(b(p.label()).size(16.0));
                            if is_ready {
                                chip(ui, "bereit", GREEN);
                            } else {
                                chip(ui, "nicht eingerichtet", MUTED);
                            }
                            for r in &roles {
                                chip(ui, r, ACCENT);
                            }
                            if !p.key_url().is_empty() && !is_ready {
                                ui.hyperlink_to("Schlüssel holen ↗", p.key_url());
                            }
                        });
                        hint(ui, p.blurb());
                        egui::Grid::new(("eng", p.id())).num_columns(2).spacing([10.0, 7.0]).show(ui, |ui| {
                            if p.key_required() || p == Provider::Custom {
                                ui.label(RichText::new("API-Schlüssel").color(MUTED));
                                ui.horizontal(|ui| {
                                    let mut key = self.keys.0.get(p.id()).cloned().unwrap_or_default();
                                    let show = self.show_key == Some(p);
                                    let hint_txt = if from_env { format!("aus Umgebungsvariable {}", p.env_var()) } else if p == Provider::Custom { "optional".into() } else { "hier einfügen".into() };
                                    if ui.add(egui::TextEdit::singleline(&mut key).password(!show).hint_text(hint_txt).desired_width(180.0)).changed() {
                                        self.keys.0.insert(p.id().to_string(), key.trim().to_string());
                                        keys_changed = true;
                                    }
                                    if ui.small_button(if show { "🙈" } else { "👁" }).on_hover_text("Schlüssel anzeigen oder verbergen").clicked() {
                                        self.show_key = if show { None } else { Some(p) };
                                    }
                                });
                                ui.end_row();
                            }
                            let e = self.engine_mut(p);
                            if p == Provider::Custom {
                                ch |= field_hint(ui, "Adresse", &mut e.base_url, "http://localhost:11434/v1", "Jeder Dienst mit OpenAI-kompatibler Schnittstelle: Ollama, LM Studio, Azure, Mistral, OpenRouter …");
                            }
                            ui.label(RichText::new("Modell").color(MUTED));
                            ui.horizontal(|ui| {
                                ch |= ui.add(egui::TextEdit::singleline(&mut e.model).desired_width(180.0)).changed();
                                egui::ComboBox::from_id_salt(("models", p.id())).selected_text("wählen").width(80.0).show_ui(ui, |ui| {
                                    for m in p.suggested_models() {
                                        ch |= ui.selectable_value(&mut e.model, m.to_string(), format!("★ {m}")).changed();
                                    }
                                    for m in &fetched {
                                        ch |= ui.selectable_value(&mut e.model, m.clone(), m).changed();
                                    }
                                });
                            });
                            ui.end_row();
                        });
                        ui.horizontal_wrapped(|ui| {
                            if let Some(secs) = testing {
                                spinner_line(ui, "Teste Verbindung", secs);
                            } else if ui.add_enabled(is_ready, egui::Button::new("Verbindung testen")).clicked() {
                                test = Some(p);
                            }
                            if loading {
                                ui.add(egui::Spinner::new().color(ACCENT));
                            } else if ui.add_enabled(is_ready, egui::Button::new("Modelle laden")).on_hover_text("Holt die aktuelle Modellliste beim Anbieter.").clicked() {
                                models = Some(p);
                            }
                            match status {
                                Some(Ok(s)) => {
                                    ui.label(RichText::new(format!("✔ {s}")).color(GREEN));
                                }
                                Some(Err(e)) => {
                                    ui.label(RichText::new(format!("⚠ {e}")).color(RED));
                                }
                                None => {}
                            }
                        });
                    });
                }
            });
            ui.add_space(10.0);
        }
        card(ui, |ui| {
            section(ui, "Sicherheit");
            hint(ui, "Schlüssel werden getrennt von deiner Datenbank in einer nur für dich lesbaren Datei gespeichert und nie exportiert. Alternativ liest die App die üblichen Umgebungsvariablen (z. B. ANTHROPIC_API_KEY). Die App spricht direkt und verschlüsselt mit dem Anbieter, ohne Zwischenserver.");
        });
        if keys_changed && self.persist {
            if let Err(e) = self.keys.save() {
                self.notify_err(&ctx, format!("Schlüssel konnte nicht gespeichert werden: {e}"));
            }
        }
        if let Some(p) = test {
            self.start_test(&ctx, p);
        }
        if let Some(p) = models {
            self.start_models(&ctx, p);
        }
        if ch {
            self.changed();
        }
    }

    fn settings_profiles(&mut self, ui: &mut egui::Ui) {
        self.guide(
            ui,
            "Zielgruppen",
            "Eine Zielgruppe beschreibt Branche, Organisationstyp, Ansprechpartner, Land und Datenschutzregeln. Am einfachsten erstellst du sie in Schritt 1 mit einem Satz und der AI. Hier kannst du alle Zielgruppen verwalten.",
            &[],
        );
        let mut add = false;
        let mut del = None;
        ui.columns(2, |cols| {
            card(&mut cols[0], |ui| {
                section(ui, "Alle Zielgruppen");
                for p in &self.db.profiles {
                    ui.horizontal(|ui| {
                        if ui.selectable_label(self.sel_profile == p.id, &p.name).clicked() {
                            self.sel_profile = p.id;
                        }
                        let used = self.db.campaigns.iter().filter(|c| c.profile_id == p.id).count();
                        if used > 0 {
                            chip(ui, &format!("{used} Auftrag/Aufträge"), MUTED);
                        }
                    });
                }
                ui.add_space(6.0);
                if primary(ui, "+ Leere Zielgruppe").clicked() {
                    add = true;
                }
            });
            if let Some(i) = self.db.profiles.iter().position(|p| p.id == self.sel_profile) {
                let id = self.db.profiles[i].id;
                let used = self.db.campaigns.iter().any(|c| c.profile_id == id);
                let mut ch = false;
                card(&mut cols[1], |ui| {
                    ch |= profile_form(ui, &mut self.db.profiles[i]);
                    ui.add_space(6.0);
                    if ui.add_enabled(!used, egui::Button::new(RichText::new("Löschen").color(RED))).on_disabled_hover_text("Wird noch von einem Auftrag verwendet.").clicked() {
                        del = Some(id);
                    }
                });
                if ch {
                    self.changed();
                }
            }
        });
        if add {
            let id = self.db.new_id();
            self.db.profiles.push(Profile { id, name: "Neue Zielgruppe".into(), retention_days: 365, followup_days: 10, language: "Deutsch".into(), ..Default::default() });
            self.sel_profile = id;
            self.changed();
        }
        if let Some(id) = del {
            self.db.profiles.retain(|p| p.id != id);
            self.sel_profile = self.db.profiles.first().map(|p| p.id).unwrap_or(0);
            self.changed();
        }
    }

    fn settings_templates(&mut self, ui: &mut egui::Ui) {
        self.guide(
            ui,
            "Vorlagen für Anschreiben",
            "Platzhalter in doppelten geschweiften Klammern werden pro Kontakt ersetzt. Klick auf einen Platzhalter, um ihn zu kopieren.",
            &[],
        );
        let ctx = ui.ctx().clone();
        let mut ch = false;
        let mut add = false;
        let mut del = None;
        card(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                for (p, tip) in [
                    ("{{anrede}}", "Sehr geehrte Frau Dr. Muster"),
                    ("{{vorname}}", "Vorname"),
                    ("{{nachname}}", "Nachname"),
                    ("{{funktion}}", "Funktion des Kontakts"),
                    ("{{organisation}}", "Name der Organisation"),
                    ("{{ort}}", "Ort"),
                    ("{{abteilung}}", "Abteilung"),
                    ("{{position}}", "gesuchte Position aus dem Auftrag"),
                    ("{{stelle}}", "offene Stelle der Organisation, falls bekannt"),
                    ("{{kandidat}}", "Kurzprofil aus dem Auftrag"),
                    ("{{absender}}", "dein Name"),
                    ("{{firma}}", "deine Firma"),
                    ("{{signatur}}", "deine Signatur"),
                ] {
                    if ui.add(egui::Button::new(RichText::new(p).family(egui::FontFamily::Monospace).size(12.5).color(ACCENT)).fill(ACCENT_SOFT)).on_hover_text(tip).clicked() {
                        ctx.copy_text(p.to_string());
                    }
                }
            });
        });
        ui.add_space(8.0);
        for t in self.db.templates.iter_mut() {
            card(ui, |ui| {
                egui::CollapsingHeader::new(b(&t.name).size(15.0)).id_salt(("tpl", t.id)).show(ui, |ui| {
                    egui::Grid::new(("tplg", t.id)).num_columns(2).spacing([12.0, 7.0]).show(ui, |ui| {
                        ch |= field(ui, "Name", &mut t.name);
                        ch |= field(ui, "Sprache", &mut t.language);
                        ch |= field(ui, "Betreff", &mut t.subject);
                    });
                    ch |= ui.add(egui::TextEdit::multiline(&mut t.body).desired_rows(10).desired_width(f32::INFINITY)).changed();
                    if ui.button(RichText::new("Vorlage löschen").color(RED)).clicked() {
                        del = Some(t.id);
                    }
                });
            });
            ui.add_space(6.0);
        }
        if primary(ui, "+ Vorlage").clicked() {
            add = true;
        }
        if add {
            let id = self.db.new_id();
            self.db.templates.push(Template { id, name: "Neue Vorlage".into(), language: "Deutsch".into(), subject: "{{position}}".into(), body: "{{anrede}},\n\n\n\nMit freundlichen Grüßen\n{{absender}}\n{{signatur}}".into() });
            ch = true;
        }
        if let Some(id) = del {
            if self.db.templates.len() > 1 {
                self.db.templates.retain(|t| t.id != id);
                ch = true;
            }
        }
        if ch {
            self.changed();
        }
    }

    fn settings_sender(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        let mut ch = false;
        ui.columns(2, |cols| {
            card(&mut cols[0], |ui| {
                section(ui, "Absender");
                hint(ui, "Erscheint in Anschreiben und als Absender der Outlook-Entwürfe.");
                egui::Grid::new("sender").num_columns(2).spacing([12.0, 7.0]).show(ui, |ui| {
                    let s = &mut self.db.settings;
                    ch |= field(ui, "Name", &mut s.sender_name);
                    ch |= field(ui, "Firma", &mut s.sender_company);
                    ch |= field(ui, "E-Mail", &mut s.sender_email);
                    ui.label(RichText::new("Signatur").color(MUTED));
                    ch |= ui.add(egui::TextEdit::multiline(&mut s.signature).desired_rows(3).desired_width(f32::INFINITY)).changed();
                    ui.end_row();
                });
            });
            card(&mut cols[1], |ui| {
                section(ui, "Deine Daten");
                hint(ui, "Alles liegt lokal auf deinem Computer in einer Datei. Bei jedem Speichern wird eine Sicherung der vorherigen Version angelegt.");
                ui.label(RichText::new(data_dir().display().to_string()).family(egui::FontFamily::Monospace).size(12.0));
                ui.horizontal(|ui| {
                    if ui.button("Ordner öffnen").clicked() {
                        open_folder(&data_dir());
                    }
                    if ui.button("Sicherung jetzt").clicked() {
                        let dir = data_dir().join("Sicherungen");
                        let _ = std::fs::create_dir_all(&dir);
                        let ok = std::fs::write(dir.join(format!("datenbank_{}.json", today())), serde_json::to_string_pretty(&self.db).unwrap_or_default()).is_ok();
                        self.notify(&ctx, if ok { "Sicherung gespeichert" } else { "Sicherung fehlgeschlagen" });
                    }
                });
                ui.separator();
                section(ui, "Neu anfangen");
                ui.checkbox(&mut self.confirm_reset, "Ich will die aktuellen Daten ersetzen");
                ui.horizontal(|ui| {
                    if ui.add_enabled(self.confirm_reset, egui::Button::new("Mit leerer Datenbank starten")).on_hover_text("Behält Zielgruppen, Vorlagen, Absender und Engines.").clicked() {
                        let settings = self.db.settings.clone();
                        self.db = sample::empty_db();
                        self.db.settings = settings;
                        self.campaign = 0;
                        self.confirm_reset = false;
                        self.sample_mode = false;
                        self.review.clear();
                        self.changed();
                    }
                    if ui.add_enabled(self.confirm_reset, egui::Button::new("Beispieldaten laden")).clicked() {
                        let settings = self.db.settings.clone();
                        self.db = sample::sample_db();
                        self.db.settings.engines = settings.engines;
                        self.db.settings.research_engine = settings.research_engine;
                        self.db.settings.writing_engine = settings.writing_engine;
                        self.campaign = self.db.campaigns.first().map(|c| c.id).unwrap_or(0);
                        self.confirm_reset = false;
                        self.changed();
                    }
                });
            });
        });
        if ch {
            self.changed();
        }
    }

    // ======================= HILFE =======================

    pub(crate) fn page_help(&mut self, ui: &mut egui::Ui) {
        let mut goto = None;
        ui.columns(2, |cols| {
            card(&mut cols[0], |ui| {
                section(ui, "In 5 Minuten startklar");
                for (i, (t, d, p)) in [
                    ("Engine verbinden", "Unter Einstellungen einen API-Schlüssel für Claude, ChatGPT, Gemini oder Perplexity einfügen und testen. Ohne Schlüssel geht es über Kopieren und Einfügen.", Page::Einstellungen),
                    ("Auftrag anlegen", "Position, Kurzprofil und Zielgruppe in einem Satz. Unterlagen ins Fenster ziehen.", Page::Auftrag),
                    ("Recherche starten", "Klein anfangen: eine Region, 10 bis 15 Organisationen. Treffer durchsehen, übernehmen.", Page::Recherche),
                    ("Stichprobe prüfen", "Mindestens jeden fünften Kontakt selbst oder per AI gegen die Quelle prüfen. Dubletten zusammenführen.", Page::Pruefen),
                    ("Anschreiben freigeben", "Entwürfe lesen, freigeben, als Outlook-Entwurf exportieren und selbst senden.", Page::Anschreiben),
                    ("Nachhalten", "Wiedervorlagen abhaken, Antworten einfügen und einordnen.", Page::Nachhalten),
                ]
                .into_iter()
                .enumerate()
                {
                    ui.horizontal(|ui| {
                        chip(ui, &format!("{}", i + 1), ACCENT);
                        if ui.link(b(t).color(ACCENT)).clicked() {
                            goto = Some(p);
                        }
                    });
                    ui.label(RichText::new(d).color(MUTED));
                    ui.add_space(4.0);
                }
            });
            card(&mut cols[1], |ui| {
                section(ui, "Häufige Fragen");
                for (q, a) in [
                    ("Was kostet die AI?", "Du zahlst direkt beim Anbieter nach Verbrauch. Eine Recherche mit 15 Organisationen liegt je nach Modell meist bei wenigen Cent bis rund einem Euro. Den Verbrauch siehst du auf der Startseite."),
                    ("Wie verlässlich ist die Recherche?", "Gut als Vorarbeit, nicht als Wahrheit. Jede Zeile hat eine Quelle, unsichere Treffer sind markiert. Deshalb gibt es Schritt 3: Stichproben prüfen, bevor du schreibst."),
                    ("Wird automatisch etwas gesendet?", "Nein. Jedes Anschreiben gibst du einzeln frei, und gesendet wird aus deinem eigenen Outlook."),
                    ("Wie komme ich ins CRM?", "In Schritt 3 die CSV-Dateien für Firmen und Kontakte erzeugen und im CRM importieren (Zoho: Module → Importieren). Den CRM-Bestand kannst du umgekehrt einlesen, um Dubletten zu vermeiden."),
                    ("Ich habe keinen API-Schlüssel.", "Dann nutzt du in Schritt 2 „Alternative ohne Engine“: Auftrag kopieren, in Claude, ChatGPT oder Perplexity einfügen, Antwort zurückkopieren. Alles andere funktioniert gleich."),
                    ("Andere Branche oder anderes Land?", "Lege in Schritt 1 eine neue Zielgruppe an, z. B. „Hotels mit Küchenchef-Stellen in Tirol“. Sprache, Anrede und Datenschutzregeln werden passend gesetzt."),
                    ("Wo liegen meine Daten?", "Lokal auf deinem Computer (Einstellungen → Absender & Daten). Es gibt keinen Server und kein Konto."),
                ] {
                    egui::CollapsingHeader::new(b(q)).id_salt(q).show(ui, |ui| {
                        ui.label(a);
                    });
                }
                ui.separator();
                section(ui, "Begriffe");
                for (t, d) in [
                    ("Engine", "der AI-Dienst im Hintergrund, z. B. Claude oder ChatGPT"),
                    ("Zielgruppe", "welche Organisationen und Ansprechpartner du suchst, in welchem Land"),
                    ("Stichprobe", "einige Kontakte selbst nachprüfen, um die Qualität einzuschätzen"),
                    ("Dublette", "dieselbe Organisation doppelt, z. B. mit und ohne Rechtsform"),
                    ("Freigabe", "deine ausdrückliche Bestätigung, dass ein Text so raus darf"),
                    ("Wiedervorlage", "Erinnerung, bei einem Kontakt nachzufassen"),
                ] {
                    ui.horizontal_wrapped(|ui| {
                        ui.label(b(t));
                        ui.label(RichText::new(d).color(MUTED));
                    });
                }
            });
        });
        ui.add_space(10.0);
        egui::CollapsingHeader::new(b("Konzept & Hintergrund").size(16.0)).id_salt("konzept").show(ui, |ui| {
            card(ui, |ui| {
                for line in include_str!("../KONZEPT.md").lines() {
                    if let Some(h) = line.strip_prefix("# ") {
                        ui.label(b(h).size(22.0));
                    } else if let Some(h) = line.strip_prefix("## ") {
                        ui.add_space(6.0);
                        ui.label(b(h).size(17.0).color(ACCENT));
                    } else if let Some(h) = line.strip_prefix("### ") {
                        ui.label(b(h).size(15.0));
                    } else if let Some(item) = line.trim_start().strip_prefix("- ") {
                        ui.horizontal_wrapped(|ui| {
                            ui.label("•");
                            ui.label(item.replace("**", ""));
                        });
                    } else if !line.trim().is_empty() {
                        ui.label(line.replace("**", ""));
                    }
                }
            });
        });
        let _ = Margin::same(0);
        if let Some(p) = goto {
            if p == Page::Einstellungen {
                self.set_tab = SetTab::Engines;
            }
            self.go(p);
        }
    }
}
