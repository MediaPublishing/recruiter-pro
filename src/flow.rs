//! The guided flow: start page and the five steps.
use crate::ai::Provider;
use crate::app::*;
use crate::model::*;
use eframe::egui::{self, Color32, CornerRadius, Margin, RichText, Stroke};

fn stat(ui: &mut egui::Ui, value: String, label: &str, color: Color32, width: f32) {
    egui::Frame::new()
        .fill(Color32::WHITE)
        .stroke(Stroke::new(1.0, BORDER))
        .corner_radius(CornerRadius::same(12))
        .inner_margin(Margin::symmetric(16, 12))
        .show(ui, |ui| {
            ui.set_width(width);
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 2.0;
                ui.label(b(value).size(26.0).color(color));
                ui.label(RichText::new(label).color(MUTED).size(13.0));
            });
        });
}

impl RecruiterApp {
    // ======================= START =======================

    pub(crate) fn page_start(&mut self, ui: &mut egui::Ui) {
        let (head, text, button, target) = self.next_action();
        egui::Frame::new()
            .fill(NAV_BG)
            .corner_radius(CornerRadius::same(14))
            .inner_margin(Margin::symmetric(24, 20))
            .show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                ui.label(RichText::new("ALS NÄCHSTES").size(11.5).color(Color32::from_rgb(140, 165, 255)));
                ui.label(b(&head).size(22.0).color(Color32::WHITE));
                ui.label(RichText::new(&text).color(Color32::from_gray(200)));
                ui.add_space(6.0);
                if big_primary(ui, &format!("{button}  →")).clicked() {
                    if target == Page::Auftrag && self.current_campaign().is_none() {
                        self.new_campaign();
                    } else {
                        if target == Page::Einstellungen {
                            self.set_tab = SetTab::Engines;
                        }
                        self.go(target);
                    }
                }
            });
        ui.add_space(12.0);

        let t = today();
        let cid = self.campaign;
        let org_ids = self.campaign_org_ids();
        let contacts_total = self.db.contacts.iter().filter(|c| org_ids.contains(&c.org_id)).count();
        let verified = self.db.contacts.iter().filter(|c| org_ids.contains(&c.org_id) && c.check == Check::Bestaetigt).count();
        let jobs = self.db.jobs.iter().filter(|j| j.active && org_ids.contains(&j.org_id)).count();
        let open = self.db.drafts.iter().filter(|d| d.campaign_id == cid && matches!(d.state, DraftState::Entwurf | DraftState::Freigegeben)).count();
        let sent = self.db.drafts.iter().filter(|d| d.campaign_id == cid && d.state == DraftState::Versendet).count();
        let due = self.db.followups.iter().filter(|f| !f.done && f.due <= t).count();
        // 6 tiles in one row when there is room, otherwise 2 rows of 3
        let tiles = [
            (org_ids.len().to_string(), "Organisationen", ACCENT),
            (format!("{verified}/{contacts_total}"), "Kontakte bestätigt", GREEN),
            (jobs.to_string(), "offene Stellen", PURPLE),
            (open.to_string(), "Anschreiben offen", ORANGE),
            (sent.to_string(), "versendet", GREEN),
            (due.to_string(), "Wiedervorlagen fällig", if due > 0 { RED } else { MUTED }),
        ];
        let avail = ui.available_width();
        let per_row = if avail > 900.0 { 6 } else { 3 };
        let w = (avail - (per_row as f32 - 1.0) * 10.0) / per_row as f32 - 34.0;
        for row in tiles.chunks(per_row) {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 10.0;
                for (v, l, c) in row {
                    stat(ui, v.clone(), l, *c, w);
                }
            });
            ui.add_space(4.0);
        }
        ui.add_space(12.0);

        let mut goto = None;
        ui.columns(2, |cols| {
            card(&mut cols[0], |ui| {
                section(ui, "Dein Fortschritt");
                hint(ui, "Fünf Schritte, von der Zielgruppe bis zur Antwort. Klick auf einen Schritt, um dorthin zu springen.");
                ui.add_space(4.0);
                for (i, (p, title, sub)) in Page::STEPS.iter().enumerate() {
                    let done = self.step_done(*p);
                    ui.horizontal(|ui| {
                        let (txt, col) = if done { (" ".to_string(), GREEN) } else { (format!("{}", i + 1), MUTED) };
                        let fr = egui::Frame::new().fill(col.gamma_multiply(0.14)).corner_radius(CornerRadius::same(12)).inner_margin(Margin::symmetric(8, 2)).show(ui, |ui| {
                            ui.set_min_width(10.0);
                            ui.label(b(txt).color(col));
                        });
                        if done {
                            draw_check(ui.painter(), fr.response.rect.center(), GREEN);
                        }
                        if ui.link(b(*title).color(ACCENT)).clicked() {
                            goto = Some(*p);
                        }
                        ui.label(RichText::new(*sub).color(MUTED).size(13.0));
                    });
                }
            });
            card(&mut cols[1], |ui| {
                section(ui, "Heute wichtig");
                ui.add_space(4.0);
                let mut any = false;
                for f in self.db.followups.iter().filter(|f| !f.done && f.due <= t).take(5) {
                    any = true;
                    ui.horizontal(|ui| {
                        chip(ui, "fällig", RED);
                        ui.label(format!("{}: {}", self.db.contact_name(f.contact_id), f.note));
                    });
                }
                let rep = self.db.replies.iter().filter(|r| r.outcome.is_empty()).count();
                if rep > 0 {
                    any = true;
                    ui.horizontal(|ui| {
                        chip(ui, "Antwort", PURPLE);
                        ui.label(format!("{rep} Rückmeldung(en) noch nicht eingeordnet"));
                    });
                }
                let dups = self.db.find_duplicates().len();
                if dups > 0 {
                    any = true;
                    ui.horizontal(|ui| {
                        chip(ui, "Dublette", ORANGE);
                        ui.label(format!("{dups} mögliche Dublette(n)"));
                    });
                }
                let stale = self.db.contacts.iter().filter(|c| c.check == Check::Veraltet).count();
                if stale > 0 {
                    any = true;
                    ui.horizontal(|ui| {
                        chip(ui, "veraltet", RED);
                        ui.label(format!("{stale} Kontakt(e) als veraltet markiert"));
                    });
                }
                if !any {
                    hint(ui, "Nichts Dringendes.");
                }
                ui.separator();
                let used = self.db.settings.used_tokens;
                ui.horizontal(|ui| {
                    ui.label(RichText::new("AI-Verbrauch bisher:").color(MUTED));
                    ui.label(b(format_tokens(used)));
                })
                .response
                .on_hover_text("Tokens sind die Abrechnungseinheit der AI-Anbieter. Den Preis pro Token findest du beim jeweiligen Anbieter.");
            });
        });
        if let Some(p) = goto {
            self.go(p);
        }
    }

    // ======================= 1 AUFTRAG =======================

    pub(crate) fn page_auftrag(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        self.guide(
            ui,
            "Was passiert hier?",
            "Du beschreibst, wen du vermitteln willst und welche Organisationen dafür in Frage kommen. Daraus entstehen später Recherche und Anschreiben. Das funktioniert für jede Branche und jedes Land.",
            &["Position und Kandidat beschreiben", "Zielgruppe in einem Satz beschreiben", "Unterlagen ins Fenster ziehen"],
        );
        if self.current_campaign().is_none() {
            card(ui, |ui| {
                section(ui, "Noch kein Auftrag");
                hint(ui, "Ein Auftrag ist z. B. „Weiterbildungsassistentin Gefäßchirurgie“ oder „Sous-Chef für Hotels in Tirol“.");
                if big_primary(ui, "+ Ersten Auftrag anlegen").clicked() {
                    self.new_campaign();
                }
            });
            return;
        }
        let Some(ci) = self.db.campaigns.iter().position(|c| c.id == self.campaign) else { return };
        let mut ch = false;
        let mut remove_att = None;
        let mut start_profile = false;
        let mut delete = false;
        let profiles: Vec<(u64, String)> = self.db.profiles.iter().map(|p| (p.id, p.name.clone())).collect();
        let templates: Vec<(u64, String)> = self.db.templates.iter().map(|p| (p.id, p.name.clone())).collect();
        let busy_profile = self.busy(JobKind::Profile);
        let now = ctx.input(|i| i.time);
        let elapsed = self.job_elapsed(JobKind::Profile, now).unwrap_or(0.0);
        let writing_ready = self.engine_ready(self.role_provider(Role::Writing));

        ui.columns(2, |cols| {
            card(&mut cols[0], |ui| {
                section(ui, "① Wen vermittelst du?");
                let c = &mut self.db.campaigns[ci];
                egui::Grid::new("auftrag").num_columns(2).spacing([12.0, 9.0]).show(ui, |ui| {
                    ch |= field_hint(ui, "Name des Auftrags", &mut c.name, "z. B. Gefäßchirurgie Q1", "Nur für dich, damit du Aufträge auseinanderhältst.");
                    ch |= field_hint(ui, "Gesuchte Position", &mut c.position, "z. B. Weiterbildungsassistentin Gefäßchirurgie", "Erscheint in Recherche und Anschreiben.");
                    ui.label(RichText::new("Kandidat:in (kurz)").color(MUTED)).on_hover_text("2 bis 3 Sätze, die ins Anschreiben übernommen werden. Keine sensiblen Daten.");
                    ch |= ui
                        .add(egui::TextEdit::multiline(&mut c.candidate).desired_rows(4).desired_width(f32::INFINITY).hint_text("Qualifikation, Erfahrung, Sprachkenntnisse, Verfügbarkeit"))
                        .changed();
                    ui.end_row();
                    ui.label(RichText::new("Vorlage fürs Anschreiben").color(MUTED));
                    let cur = templates.iter().find(|p| p.0 == c.template_id).map(|p| p.1.clone()).unwrap_or_default();
                    egui::ComboBox::from_id_salt("a_tpl").selected_text(cur).width(ui.available_width().clamp(120.0, 300.0)).truncate().show_ui(ui, |ui| {
                        for (id, n) in &templates {
                            ch |= ui.selectable_value(&mut c.template_id, *id, n).changed();
                        }
                    });
                    ui.end_row();
                });
                ui.add_space(6.0);
                ui.label(b("Unterlagen").size(14.0));
                egui::Frame::new()
                    .stroke(Stroke::new(1.5, Color32::from_rgb(200, 208, 230)))
                    .corner_radius(CornerRadius::same(10))
                    .fill(Color32::from_rgb(250, 251, 255))
                    .inner_margin(Margin::same(12))
                    .show(ui, |ui| {
                        ui.set_min_width(ui.available_width());
                        if c.attachments.is_empty() {
                            ui.vertical_centered(|ui| {
                                ui.label(RichText::new("📎 Lebenslauf, Zeugnisse usw. einfach in dieses Fenster ziehen").color(MUTED));
                            });
                        }
                        for (i, a) in c.attachments.iter().enumerate() {
                            let ok = std::path::Path::new(a).exists();
                            ui.horizontal(|ui| {
                                ui.label(RichText::new(if ok { "📄" } else { "⚠" }).color(if ok { ACCENT } else { ORANGE }));
                                ui.label(std::path::Path::new(a).file_name().map(|f| f.to_string_lossy().to_string()).unwrap_or(a.clone()))
                                    .on_hover_text(if ok { a.clone() } else { format!("Datei nicht gefunden: {a}") });
                                if ui.small_button("×").on_hover_text("Entfernen").clicked() {
                                    remove_att = Some(i);
                                }
                            });
                        }
                    });
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    ch |= ui.checkbox(&mut c.active, "Auftrag aktiv").changed();
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if danger(ui, "Auftrag löschen").clicked() {
                            delete = true;
                        }
                    });
                });
            });

            card(&mut cols[1], |ui| {
                section(ui, "② Wen suchst du dafür?");
                hint(ui, "Beschreibe die Zielgruppe in einem Satz. Die AI macht daraus ein Branchenprofil mit Organisationstyp, Abteilung, Ansprechpartnern, Land und Datenschutzregeln.");
                ui.add(
                    egui::TextEdit::multiline(&mut self.profile_wish)
                        .desired_rows(2)
                        .desired_width(f32::INFINITY)
                        .hint_text("z. B. Chefärzte und Personalabteilungen von Kliniken mit Gefäßchirurgie in ganz Deutschland"),
                );
                ui.horizontal(|ui| {
                    if busy_profile {
                        spinner_line(ui, "Profil wird erstellt", elapsed);
                    } else if ui.add_enabled(!self.profile_wish.trim().is_empty(), egui::Button::new(RichText::new("✨ Zielgruppe mit AI erstellen").color(Color32::WHITE).family(bold_family())).fill(ACCENT)).clicked() {
                        start_profile = true;
                    }
                    if !writing_ready {
                        ui.label(RichText::new("braucht eine AI-Engine").color(MUTED).size(12.5));
                    }
                });
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    ui.label(RichText::new("oder vorhandene:").color(MUTED));
                    let c = &mut self.db.campaigns[ci];
                    let cur = profiles.iter().find(|p| p.0 == c.profile_id).map(|p| p.1.clone()).unwrap_or_else(|| "bitte wählen".into());
                    egui::ComboBox::from_id_salt("a_prof").selected_text(cur).width((ui.available_width() - 10.0).clamp(120.0, 300.0)).truncate().show_ui(ui, |ui| {
                        for (id, n) in &profiles {
                            ch |= ui.selectable_value(&mut c.profile_id, *id, n).changed();
                        }
                    });
                });
                ui.separator();
                let pid = self.db.campaigns[ci].profile_id;
                if let Some(pi) = self.db.profiles.iter().position(|p| p.id == pid) {
                    let p = &self.db.profiles[pi];
                    ui.label(b(&p.name).size(15.0));
                    {
                        for (k, v) in [
                            ("Organisationen", format!("{} mit {}", p.org_type, p.specialization)),
                            ("Gebiet", format!("{}, {}", p.country, p.region)),
                            ("Ansprechpartner", p.roles.clone()),
                            ("Sprache & Anrede", format!("{}, {}", p.language, p.salutation.label())),
                            ("Datenschutz", format!("{}, Löschfrist {} Tage", p.privacy_regime, p.retention_days)),
                        ] {
                            ui.horizontal_wrapped(|ui| {
                                ui.allocate_ui_with_layout(egui::vec2(130.0, 18.0), egui::Layout::left_to_right(egui::Align::Center), |ui| {
                                    ui.set_min_width(130.0);
                                    ui.label(RichText::new(k).color(MUTED));
                                });
                                ui.label(v);
                            });
                        }
                    }
                    egui::CollapsingHeader::new("Details anpassen").id_salt("prof_details").show(ui, |ui| {
                        ch |= profile_form(ui, &mut self.db.profiles[pi]);
                    });
                } else {
                    ui.label(RichText::new("Noch keine Zielgruppe gewählt.").color(ORANGE));
                }
            });
        });
        if let Some(i) = remove_att {
            self.db.campaigns[ci].attachments.remove(i);
            ch = true;
        }
        if ch {
            self.changed();
        }
        if start_profile {
            let wish = self.profile_wish.clone();
            let prompt = format!(
                "Erstelle aus dieser Beschreibung ein Branchenprofil für eine Recruiting-Recherche. Beschreibung: „{wish}“\n\nAntworte nur mit JSON mit genau diesen Schlüsseln:\n{{\"name\": kurzer Name wie \"Kliniken · Gefäßchirurgie · DE\", \"industry\": Branche, \"org_type\": Organisationstyp (Singular), \"specialization\": Abteilung oder Spezialisierung, \"roles\": Zielrollen der Ansprechpartner kommagetrennt (HR/Recruiting, Leitung, Fachverantwortliche, Sekretariat), \"country\": Land, \"region\": Region oder \"landesweit\", \"language\": Sprache der Anschreiben, \"salutation\": \"FormalTitel\" | \"Formal\" | \"Informell\" (landesüblich), \"privacy_regime\": geltendes Datenschutzrecht inkl. Regeln zur Kaltakquise per Mail, \"retention_days\": Zahl, \"followup_days\": Zahl, \"search_terms\": Suchbegriffe kommagetrennt in Landessprache, \"source_types\": typische öffentliche Quellen kommagetrennt}}"
            );
            if self.start_ai(&ctx, JobKind::Profile, Role::Writing, "Du bist Experte für internationales Recruiting und Datenschutz.".into(), prompt, false, 1200) {
                self.notify(&ctx, "Zielgruppe wird erstellt …");
            }
        }
        if delete {
            let id = self.campaign;
            self.db.campaigns.retain(|c| c.id != id);
            self.db.drafts.retain(|d| d.campaign_id != id);
            for o in self.db.orgs.iter_mut() {
                o.campaign_ids.retain(|c| *c != id);
            }
            self.campaign = self.db.campaigns.first().map(|c| c.id).unwrap_or(0);
            self.changed();
            return;
        }
        if self.step_done(Page::Auftrag) {
            self.next_footer(ui, "Weiter zur Recherche", Page::Recherche);
        }
    }

    // ======================= 2 RECHERCHE =======================

    pub(crate) fn page_research(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        self.guide(
            ui,
            "Was passiert hier?",
            "Die AI durchsucht das Web nach passenden Organisationen, Ansprechpartnern und offenen Stellen und liefert zu jeder Zeile die Quelle. Nichts landet ungesehen in deiner Datenbank: Du siehst die Treffer zuerst und entscheidest, was du übernimmst.",
            &["Gebiet eingrenzen", "Recherche starten", "Treffer durchsehen und übernehmen"],
        );
        let Some(camp) = self.current_campaign() else {
            hint(ui, "Lege zuerst in Schritt 1 einen Auftrag an.");
            return;
        };
        if self.db.profile(camp.profile_id).is_none() {
            card(ui, |ui| {
                ui.label(RichText::new("Für diesen Auftrag fehlt noch die Zielgruppe.").color(ORANGE));
            });
            self.next_footer(ui, "Zurück zu Schritt 1", Page::Auftrag);
            return;
        }
        let p = self.current_profile();
        let now = ctx.input(|i| i.time);
        let running = self.job_elapsed(JobKind::Research, now);
        let research_ready = self.engine_ready(self.role_provider(Role::Research));
        let mut start = false;

        card(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new("Gesucht:").color(MUTED));
                ui.label(b(format!("{} mit {}", p.org_type, p.specialization)));
                ui.label(RichText::new("· Ansprechpartner:").color(MUTED));
                ui.label(&p.roles);
            });
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new("Gebiet").color(MUTED)).on_hover_text("Tipp: Große Länder in Regionen aufteilen (z. B. ein Bundesland pro Lauf). Das macht die Ergebnisse genauer.");
                ui.label(b(&p.country));
                if ui.add(egui::TextEdit::singleline(&mut self.region).hint_text(format!("Region (leer = {})", p.region)).desired_width(240.0)).changed() {
                    self.prompt = self.build_prompt(true);
                }
                ui.add_space(12.0);
                ui.label(RichText::new("max. Organisationen").color(MUTED)).on_hover_text("Kleine Läufe sind genauer und günstiger. Starte mit 10 bis 15.");
                if ui.add(egui::Slider::new(&mut self.batch, 5..=40)).changed() {
                    self.prompt = self.build_prompt(true);
                }
            });
            ui.add_space(4.0);
            self.engine_badge(ui, Role::Research);
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                if let Some(secs) = running {
                    spinner_line(ui, "Die AI durchsucht das Web. Das dauert meist 1 bis 5 Minuten", secs);
                } else if ui.add_enabled(research_ready, egui::Button::new(RichText::new("🔍  Recherche starten").color(Color32::WHITE).family(bold_family()).size(15.5)).fill(ACCENT).min_size(egui::vec2(220.0, 40.0))).clicked() {
                    start = true;
                }
                if !research_ready && running.is_none() {
                    ui.label(RichText::new("Keine Engine eingerichtet. Richte eine unter Einstellungen ein oder nutze unten die Alternative ohne Engine.").color(MUTED));
                }
            });
            if let Some(e) = &self.research_error {
                ui.add_space(4.0);
                ui.label(RichText::new(format!("⚠ {e}")).color(RED));
            }
        });
        if start {
            self.research_error = None;
            self.review_raw.clear();
            let prompt = self.build_prompt(false);
            self.start_ai(&ctx, JobKind::Research, Role::Research, "Du bist ein gründlicher Rechercheassistent für Personalvermittlung. Du nutzt die Websuche, belegst jede Angabe mit einer Quelle und erfindest nie Kontaktdaten.".into(), prompt, true, 16000);
        }
        ui.add_space(10.0);

        if !self.review.is_empty() {
            self.review_table(ui);
        } else if let Some(msg) = &self.last_import {
            card(ui, |ui| {
                ui.label(RichText::new(format!("✔ {msg}")).color(GREEN));
                hint(ui, "Du kannst eine weitere Region recherchieren oder mit Schritt 3 weitermachen.");
            });
        }
        if !self.review_raw.is_empty() {
            egui::CollapsingHeader::new("Vollständige Antwort der Engine anzeigen").id_salt("raw").show(ui, |ui| {
                let mut raw = self.review_raw.clone();
                ui.add(egui::TextEdit::multiline(&mut raw).desired_rows(10).desired_width(f32::INFINITY).font(egui::TextStyle::Monospace));
            });
        }

        ui.add_space(10.0);
        egui::CollapsingHeader::new(b("Alternative ohne Engine: Auftrag kopieren und Ergebnis einfügen").color(MUTED)).id_salt("manual").show(ui, |ui| {
            hint(ui, "Für alle, die keinen API-Schlüssel nutzen wollen: Kopiere den Auftrag in Claude, ChatGPT oder Perplexity (mit Websuche), kopiere die Tabelle aus der Antwort und füge sie rechts ein.");
            ui.columns(2, |cols| {
                card(&mut cols[0], |ui| {
                    ui.horizontal(|ui| {
                        section(ui, "Auftrag");
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if primary(ui, "Kopieren").clicked() {
                                ctx.copy_text(self.prompt.clone());
                                self.toast = Some(("Auftrag kopiert. Füge ihn jetzt in dein AI-Werkzeug ein.".into(), ctx.input(|i| i.time) + 4.0, false));
                            }
                        });
                    });
                    ui.add(egui::TextEdit::multiline(&mut self.prompt).desired_rows(14).desired_width(f32::INFINITY).font(egui::TextStyle::Monospace));
                });
                card(&mut cols[1], |ui| {
                    section(ui, "Antwort einfügen");
                    ui.add(egui::TextEdit::multiline(&mut self.import_text).desired_rows(14).desired_width(f32::INFINITY).font(egui::TextStyle::Monospace).hint_text("Füge hier die ganze Antwort ein. Die Tabelle wird automatisch erkannt."));
                    if primary(ui, "Einlesen").clicked() {
                        let csv = crate::ai::extract_csv(&self.import_text);
                        let rows = parse_research(if csv.is_empty() { &self.import_text } else { &csv });
                        if rows.is_empty() {
                            self.toast = Some(("Keine Tabelle erkannt. Die erste Zeile muss die Spaltennamen enthalten (organisation;ort;…).".into(), ctx.input(|i| i.time) + 7.0, true));
                        } else {
                            self.review = rows.into_iter().map(|r| (r, true)).collect();
                            for (r, sel) in self.review.iter_mut() {
                                *sel = self.db.classify_row(r) != RowState::Blocked;
                            }
                            self.import_text.clear();
                        }
                    }
                });
            });
        });
        if self.step_done(Page::Recherche) && self.review.is_empty() {
            self.next_footer(ui, "Weiter zu Prüfen & Abgleichen", Page::Pruefen);
        }
    }

    fn review_table(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        let states: Vec<RowState> = self.review.iter().map(|(r, _)| self.db.classify_row(r)).collect();
        let count = |s: RowState| states.iter().filter(|x| **x == s).count();
        let uncertain = self.review.iter().filter(|(r, _)| r.uncertain()).count();
        let no_source = self.review.iter().filter(|(r, _)| r.source.trim().is_empty()).count();
        let mut accept = false;
        let mut discard = false;
        card(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                section(ui, &format!("{} Treffer zur Durchsicht", self.review.len()));
                chip(ui, &format!("{} neue Organisationen", count(RowState::NewOrg)), ACCENT);
                chip(ui, &format!("{} neue Kontakte bei bekannten", count(RowState::NewContact)), GREEN);
                chip(ui, &format!("{} schon bekannt", count(RowState::KnownContact)), MUTED);
                if count(RowState::Blocked) > 0 {
                    chip(ui, &format!("{} gesperrt", count(RowState::Blocked)), RED);
                }
                if uncertain > 0 {
                    chip(ui, &format!("{uncertain} unsicher"), ORANGE);
                }
                if no_source > 0 {
                    chip(ui, &format!("{no_source} ohne Quelle"), RED);
                }
            });
            hint(ui, "Häkchen weg bei allem, was nicht passt. Klick auf „Quelle“, um eine Angabe im Browser zu prüfen. Bekannte Organisationen werden ergänzt, nicht doppelt angelegt.");
            ui.add_space(4.0);
            egui::ScrollArea::horizontal().id_salt("review_scroll").show(ui, |ui| egui::Grid::new("review").num_columns(7).striped(true).spacing([12.0, 6.0]).min_col_width(20.0).show(ui, |ui| {
                ui.label("");
                for h in ["Organisation", "Ansprechpartner", "Funktion", "E-Mail", "Quelle", "Hinweis"] {
                    ui.label(RichText::new(h).color(MUTED).size(13.0));
                }
                ui.end_row();
                for (i, (r, sel)) in self.review.iter_mut().enumerate() {
                    ui.checkbox(sel, "");
                    ui.vertical(|ui| {
                        ui.set_min_width(190.0);
                        ui.spacing_mut().item_spacing.y = 0.0;
                        ui.label(b(&r.organisation).size(13.5));
                        ui.label(RichText::new(format!("{} {}", r.city, r.region)).size(12.0).color(MUTED));
                    });
                    ui.label(RichText::new(r.person()).size(13.5));
                    ui.label(RichText::new(&r.role).size(13.0));
                    ui.label(RichText::new(&r.email).size(13.0));
                    let src = r.source.split_whitespace().next().unwrap_or("").to_string();
                    if src.starts_with("http") {
                        ui.hyperlink_to("Quelle ↗", src).on_hover_text(&r.source);
                    } else {
                        ui.label(RichText::new("fehlt").color(RED));
                    }
                    ui.horizontal(|ui| {
                        match states[i] {
                            RowState::NewOrg => chip(ui, "neu", ACCENT),
                            RowState::NewContact => chip(ui, "neuer Kontakt", GREEN),
                            RowState::KnownContact => chip(ui, "bekannt", MUTED),
                            RowState::Blocked => chip(ui, "gesperrt", RED),
                        }
                        if r.uncertain() {
                            chip(ui, "unsicher", ORANGE);
                        }
                        if !r.job.is_empty() {
                            chip(ui, "Stelle", PURPLE);
                        }
                    });
                    ui.end_row();
                }
            }));
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                let n = self.review.iter().filter(|(_, s)| *s).count();
                if big_primary(ui, &format!("✔  {n} Zeilen übernehmen")).clicked() {
                    accept = true;
                }
                if ui.button("Alle").clicked() {
                    for (_, s) in self.review.iter_mut() {
                        *s = true;
                    }
                }
                if ui.button("Keine").clicked() {
                    for (_, s) in self.review.iter_mut() {
                        *s = false;
                    }
                }
                if ui.button("Unsichere abwählen").clicked() {
                    for (r, s) in self.review.iter_mut() {
                        if r.uncertain() || r.source.trim().is_empty() {
                            *s = false;
                        }
                    }
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if danger(ui, "Alles verwerfen").clicked() {
                        discard = true;
                    }
                });
            });
        });
        if accept {
            let rows: Vec<ResearchRow> = self.review.iter().filter(|(_, s)| *s).map(|(r, _)| r.clone()).collect();
            let rep = self.db.import_rows(&rows, self.campaign);
            let msg = format!(
                "Übernommen: {} neue und {} ergänzte Organisationen, {} neue und {} aktualisierte Kontakte, {} Stellen.",
                rep.new_orgs, rep.merged_orgs, rep.new_contacts, rep.updated_contacts, rep.new_jobs
            );
            self.last_import = Some(msg.clone());
            self.review.clear();
            self.prompt = self.build_prompt(true);
            self.notify(&ctx, msg);
            self.changed();
        }
        if discard {
            self.review.clear();
        }
    }

    // ======================= 3 PRÜFEN =======================

    pub(crate) fn page_check(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        self.guide(
            ui,
            "Warum prüfen?",
            "AI-Recherche findet viel, aber Namen und Durchwahlen veralten schnell, und manches ist schlicht falsch. Prüfe eine Stichprobe selbst oder lass die AI einzelne Kontakte gegen die Quelle nachprüfen. Wir empfehlen mindestens jeden fünften Kontakt, bevor du schreibst.",
            &["Dubletten zusammenführen", "Stichprobe prüfen", "Mit dem CRM abgleichen"],
        );
        let org_ids = self.campaign_org_ids();
        let contact_ids: Vec<u64> = self.db.contacts.iter().filter(|c| org_ids.contains(&c.org_id)).map(|c| c.id).collect();
        let total = contact_ids.len();
        let checked = self.db.contacts.iter().filter(|c| contact_ids.contains(&c.id) && c.check != Check::Ungeprueft).count();

        // progress
        card(ui, |ui| {
            ui.horizontal(|ui| {
                section(ui, "Stichprobe");
                ui.label(RichText::new(format!("{checked} von {total} Kontakten geprüft")).color(MUTED));
            });
            let frac = if total == 0 { 0.0 } else { checked as f32 / total as f32 };
            ui.add(egui::ProgressBar::new(frac).desired_width(ui.available_width()).fill(if frac >= 0.2 { GREEN } else { ORANGE }).corner_radius(CornerRadius::same(6)));
            if frac >= 0.2 {
                ui.label(RichText::new("✔ Genug geprüft für einen ersten Versand. Je mehr, desto besser.").color(GREEN));
            } else {
                hint(ui, &format!("Noch {} Kontakt(e) bis zur empfohlenen Stichprobe von 20 %.", ((total as f32 * 0.2).ceil() as usize).saturating_sub(checked)));
            }
        });
        ui.add_space(10.0);

        // duplicates
        let dups = self.db.find_duplicates();
        if !dups.is_empty() {
            let mut merge = None;
            let mut ignore = None;
            card(ui, |ui| {
                section(ui, &format!("Mögliche Dubletten ({})", dups.len()));
                hint(ui, "Erkannt über ähnliche Namen (ohne Rechtsform, Umlaute vereinheitlicht), gleichen Ort und gleiche Web-Adresse. Beim Zusammenführen wandern Kontakte und Stellen mit.");
                for d in &dups {
                    ui.horizontal_wrapped(|ui| {
                        chip(ui, &format!("{:.0} %", d.score * 100.0), if d.score > 0.9 { RED } else { ORANGE });
                        ui.label(b(self.db.org_name(d.a)));
                        ui.label("↔");
                        ui.label(b(self.db.org_name(d.b)));
                        ui.label(RichText::new(&d.reason).color(MUTED).size(13.0));
                        if primary(ui, "Zusammenführen").clicked() {
                            merge = Some((d.a, d.b));
                        }
                        if ui.button("Kein Duplikat").clicked() {
                            ignore = Some((d.a, d.b));
                        }
                    });
                }
            });
            if let Some((a, b)) = merge {
                self.db.merge_orgs(a, b);
                self.notify(&ctx, "Zusammengeführt");
                self.changed();
            }
            if let Some(p) = ignore {
                self.db.ignored_dups.push(p);
                self.changed();
            }
            ui.add_space(10.0);
        }

        // check list
        let now = ctx.input(|i| i.time);
        let mut set_check: Option<(u64, Check)> = None;
        let mut start_verify: Vec<u64> = vec![];
        let mut apply: Option<u64> = None;
        let research_ready = self.engine_ready(self.role_provider(Role::Research));
        card(ui, |ui| {
            ui.horizontal(|ui| {
                section(ui, "Kontakte prüfen");
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let open: Vec<u64> = self.db.contacts.iter().filter(|c| contact_ids.contains(&c.id) && c.check == Check::Ungeprueft && !self.verify.contains_key(&c.id)).map(|c| c.id).take(5).collect();
                    if ui
                        .add_enabled(research_ready && !open.is_empty(), egui::Button::new("🔎 Nächste 5 mit AI prüfen"))
                        .on_hover_text("Die AI sucht jeden Kontakt erneut im Web und meldet Abweichungen. Du entscheidest, ob du Korrekturen übernimmst.")
                        .clicked()
                    {
                        start_verify = open;
                    }
                    ui.checkbox(&mut self.only_verified, "nur ungeprüfte").on_hover_text("Blendet bereits geprüfte Kontakte aus.");
                });
            });
            self.engine_badge(ui, Role::Research);
            ui.add_space(4.0);
            let mut shown = 0;
            for c in self.db.contacts.iter().filter(|c| contact_ids.contains(&c.id)) {
                if self.only_verified && c.check != Check::Ungeprueft {
                    continue;
                }
                shown += 1;
                egui::Frame::new().stroke(Stroke::new(1.0, BORDER)).corner_radius(CornerRadius::same(10)).inner_margin(Margin::symmetric(12, 8)).show(ui, |ui| {
                    ui.set_min_width(ui.available_width());
                    ui.horizontal(|ui| {
                        chip(ui, c.check.label(), check_color(c.check));
                        ui.vertical(|ui| {
                            ui.spacing_mut().item_spacing.y = 1.0;
                            ui.horizontal(|ui| {
                                ui.label(b(c.full_name()));
                                ui.label(RichText::new(format!("{} · {}", c.role, self.db.org_name(c.org_id))).color(MUTED).size(13.0));
                            });
                            ui.horizontal(|ui| {
                                ui.label(RichText::new(&c.email).size(12.5));
                                let src = c.source.split_whitespace().next().unwrap_or("").to_string();
                                if src.starts_with("http") {
                                    ui.hyperlink_to(RichText::new("Quelle ↗").size(12.5), src);
                                }
                            });
                        });
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if let Some(secs) = self.job_elapsed(JobKind::Verify(c.id), now) {
                                ui.add(egui::Spinner::new().color(ACCENT));
                                ui.label(RichText::new(format!("{secs:.0} s")).color(ACCENT));
                            } else if ui.add_enabled(research_ready, egui::Button::new("🔎 AI")).on_hover_text("Diesen Kontakt mit AI im Web nachprüfen").clicked() {
                                start_verify.push(c.id);
                            }
                            if ui.button(RichText::new("✗ veraltet").color(RED)).on_hover_text("Stimmt nicht mehr. Der Kontakt bekommt kein Anschreiben.").clicked() {
                                set_check = Some((c.id, Check::Veraltet));
                            }
                            if ui.button(RichText::new("✔ stimmt").color(GREEN)).on_hover_text("Du hast die Angaben geprüft. Heutiges Datum wird gespeichert.").clicked() {
                                set_check = Some((c.id, Check::Bestaetigt));
                            }
                        });
                    });
                    if let Some(v) = self.verify.get(&c.id) {
                        let (txt, col) = match v.status.as_str() {
                            "bestaetigt" => ("AI: Angaben bestätigt", GREEN),
                            "abweichend" => ("AI: Abweichung gefunden", ORANGE),
                            "nicht_gefunden" => ("AI: Nicht mehr auffindbar", RED),
                            _ => ("AI: Ergebnis unklar", MUTED),
                        };
                        ui.horizontal_wrapped(|ui| {
                            chip(ui, txt, col);
                            if !v.note.is_empty() {
                                ui.label(RichText::new(&v.note).size(13.0));
                            }
                            for (k, val) in &v.corrections {
                                ui.label(RichText::new(format!("{k} → {val}")).size(13.0).color(ORANGE));
                            }
                            if v.source.starts_with("http") {
                                ui.hyperlink_to("Beleg ↗", &v.source);
                            }
                            if !v.corrections.is_empty() && ui.small_button("Korrektur übernehmen").clicked() {
                                apply = Some(c.id);
                            }
                        });
                    }
                });
            }
            if shown == 0 {
                hint(ui, if total == 0 { "Noch keine Kontakte. Starte zuerst eine Recherche." } else { "Alle Kontakte sind geprüft." });
            }
        });
        if let Some((id, chk)) = set_check {
            if let Some(c) = self.db.contacts.iter_mut().find(|c| c.id == id) {
                c.check = chk;
                c.verified_on = today();
            }
            self.changed();
        }
        if let Some(id) = apply {
            if let Some(v) = self.verify.remove(&id) {
                if let Some(c) = self.db.contacts.iter_mut().find(|c| c.id == id) {
                    for (k, val) in v.corrections {
                        match k.as_str() {
                            "vorname" => c.first_name = val,
                            "nachname" => c.last_name = val,
                            "titel" => c.title = val,
                            "funktion" => c.role = val,
                            "email" => c.email = val,
                            "telefon" => c.phone = val,
                            _ => {}
                        }
                    }
                    if v.source.starts_with("http") {
                        c.source = v.source;
                    }
                    c.check = Check::Bestaetigt;
                    c.verified_on = today();
                }
                self.changed();
                self.notify(&ctx, "Korrektur übernommen und als bestätigt markiert");
            }
        }
        for id in start_verify {
            let Some(c) = self.db.contact(id).cloned() else { continue };
            let org = self.db.org(c.org_id).cloned().unwrap_or_default();
            let prompt = format!(
                "Prüfe mit der Websuche anhand offizieller, aktueller Quellen, ob diese dienstlichen Kontaktdaten stimmen.\nOrganisation: {} ({}, {}), Website: {}\nPerson: {}\nFunktion: {}\nE-Mail: {}\nTelefon: {}\nBisherige Quelle: {}\n\nAntworte nur mit JSON: {{\"status\": \"bestaetigt\" | \"abweichend\" | \"nicht_gefunden\", \"korrekturen\": {{\"vorname\": \"\", \"nachname\": \"\", \"titel\": \"\", \"funktion\": \"\", \"email\": \"\", \"telefon\": \"\"}} (nur geänderte Felder füllen), \"quelle\": \"URL des Belegs\", \"hinweis\": \"ein kurzer Satz\"}}. Erfinde nichts.",
                org.name, org.city, org.country, org.website, c.full_name(), c.role, c.email, c.phone, c.source
            );
            self.start_ai(&ctx, JobKind::Verify(id), Role::Research, "Du prüfst Kontaktdaten gewissenhaft und belegst jede Aussage mit einer Quelle.".into(), prompt, true, 2000);
        }

        ui.add_space(10.0);
        egui::CollapsingHeader::new(b("Mit dem CRM abgleichen (Zoho, HubSpot, Salesforce …)")).id_salt("crm").show(ui, |ui| {
            ui.columns(2, |cols| {
                card(&mut cols[0], |ui| {
                    section(ui, "Bestand aus dem CRM einlesen");
                    hint(ui, "Im CRM die Firmenliste als CSV exportieren (Zoho: Accounts → Exportieren) und hier einfügen. Treffer bekommen die CRM-ID, alles andere ist „neu“.");
                    ui.add(egui::TextEdit::multiline(&mut self.crm_text).desired_rows(7).desired_width(f32::INFINITY).font(egui::TextStyle::Monospace).hint_text("Record Id;Account Name;Billing City;Website"));
                    if primary(ui, "Abgleichen").clicked() {
                        let (m, total, only) = self.db.import_crm(&self.crm_text);
                        self.crm_only = only;
                        self.toast = Some((format!("{m} von {total} CRM-Einträgen zugeordnet"), ctx.input(|i| i.time) + 5.0, false));
                        self.changed();
                    }
                    if !self.crm_only.is_empty() {
                        ui.label(RichText::new(format!("Nur im CRM ({}):", self.crm_only.len())).color(MUTED));
                        for n in self.crm_only.iter().take(12) {
                            ui.label(format!("· {n}"));
                        }
                    }
                });
                card(&mut cols[1], |ui| {
                    section(ui, "Neues ins CRM übertragen");
                    let new_orgs = self.db.orgs.iter().filter(|o| o.crm_id.is_empty()).count();
                    hint(ui, &format!("{new_orgs} Organisation(en) sind noch nicht im CRM. Die Dateien passen zum Import in Zoho und lassen sich in anderen CRMs zuordnen."));
                    ui.horizontal(|ui| {
                        if primary(ui, "Firmen als CSV").clicked() {
                            let r = write_export("crm_firmen.csv", self.db.export_crm_accounts());
                            self.toast = Some((r, ctx.input(|i| i.time) + 4.0, false));
                        }
                        if primary(ui, "Kontakte als CSV").clicked() {
                            let r = write_export("crm_kontakte.csv", self.db.export_crm_contacts());
                            self.toast = Some((r, ctx.input(|i| i.time) + 4.0, false));
                        }
                    });
                });
            });
        });
        if self.step_done(Page::Pruefen) {
            self.next_footer(ui, "Weiter zu den Anschreiben", Page::Anschreiben);
        }
    }

    // ======================= 4 ANSCHREIBEN =======================

    pub(crate) fn page_drafts(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        self.guide(
            ui,
            "So kommen deine Anschreiben sicher raus",
            "Aus deiner Vorlage entsteht für jeden Kontakt ein persönlicher Entwurf. Die AI kann ihn auf die Organisation und offene Stelle zuschneiden. Nichts wird automatisch gesendet: Du gibst jeden Entwurf frei, exportierst ihn als Outlook-Entwurf mit Anhängen und sendest selbst.",
            &["Entwürfe erzeugen", "Lesen, ggf. mit AI verfeinern, freigeben", "Als Outlook-Entwurf exportieren", "Nach dem Senden „gesendet“ klicken"],
        );
        let Some(camp) = self.current_campaign() else {
            hint(ui, "Lege zuerst einen Auftrag an.");
            return;
        };
        let mut generate = false;
        card(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                section(ui, "Entwürfe erzeugen");
                ui.label(RichText::new("Vorlage").color(MUTED));
                let tpls: Vec<(u64, String)> = self.db.templates.iter().map(|t| (t.id, t.name.clone())).collect();
                if !tpls.iter().any(|t| t.0 == self.template_id) {
                    self.template_id = camp.template_id;
                }
                let cur = tpls.iter().find(|t| t.0 == self.template_id).map(|t| t.1.clone()).unwrap_or_default();
                egui::ComboBox::from_id_salt("tpl").selected_text(cur).width(260.0).show_ui(ui, |ui| {
                    for (id, n) in &tpls {
                        ui.selectable_value(&mut self.template_id, *id, n);
                    }
                });
                ui.checkbox(&mut self.only_verified, "nur bestätigte Kontakte").on_hover_text("Empfohlen: nur Kontakte anschreiben, die du geprüft hast.");
                if primary(ui, "Für alle passenden Kontakte erzeugen").clicked() {
                    generate = true;
                }
            });
            hint(ui, "Veraltete und gesperrte Kontakte werden übersprungen, ebenso Kontakte mit bestehendem Entwurf in diesem Auftrag. Vorlagen bearbeitest du unter Einstellungen.");
        });
        if generate {
            let n = self.generate_drafts(&camp);
            self.notify(&ctx, if n == 0 { "Keine neuen Entwürfe. Alle passenden Kontakte haben schon einen.".to_string() } else { format!("{n} neue Entwürfe erstellt") });
        }
        ui.add_space(10.0);

        let mut action: Option<(u64, &str)> = None;
        let mut ch = false;
        let now = ctx.input(|i| i.time);
        let writing_ready = self.engine_ready(self.role_provider(Role::Writing));
        ui.columns(2, |cols| {
            card(&mut cols[0], |ui| {
                section(ui, "Warteschlange");
                let counts = [DraftState::Entwurf, DraftState::Freigegeben, DraftState::Exportiert, DraftState::Versendet]
                    .map(|s| (s, self.db.drafts.iter().filter(|d| d.campaign_id == camp.id && d.state == s).count()));
                ui.horizontal_wrapped(|ui| {
                    for (s, n) in counts {
                        chip(ui, &format!("{n} {}", s.label()), draft_color(s));
                    }
                });
                ui.add_space(4.0);
                let mut any = false;
                for d in self.db.drafts.iter().filter(|d| d.campaign_id == camp.id && d.state != DraftState::Verworfen) {
                    any = true;
                    ui.horizontal(|ui| {
                        chip(ui, d.state.label(), draft_color(d.state));
                        let org = self.db.contact(d.contact_id).map(|c| self.db.org_name(c.org_id)).unwrap_or_default();
                        let resp = ui.add(egui::Button::selectable(self.sel_draft == d.id, self.db.contact_name(d.contact_id)).truncate());
                        if resp.on_hover_text(&org).clicked() {
                            self.sel_draft = d.id;
                        }
                    });
                }
                if !any {
                    hint(ui, "Noch keine Entwürfe. Oben „erzeugen“ klicken.");
                }
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    if ui.button("Alle freigegebenen exportieren").clicked() {
                        action = Some((0, "export_all"));
                    }
                    if ui.button("Ordner öffnen").clicked() {
                        open_folder(&data_dir().join("Entwürfe"));
                    }
                });
            });
            if let Some(i) = self.db.drafts.iter().position(|d| d.id == self.sel_draft && d.campaign_id == camp.id) {
                let contact = self.db.contact(self.db.drafts[i].contact_id).cloned().unwrap_or_default();
                let blocked = self.db.is_blocked(&contact.email);
                let did = self.db.drafts[i].id;
                let personalizing = self.job_elapsed(JobKind::Personalize(did), now);
                card(&mut cols[1], |ui| {
                    let d = &mut self.db.drafts[i];
                    ui.horizontal_wrapped(|ui| {
                        chip(ui, contact.check.label(), check_color(contact.check));
                        ui.label(RichText::new("An").color(MUTED));
                        ui.label(b(format!("{} <{}>", contact.full_name(), contact.email)));
                    });
                    if blocked {
                        ui.label(b("⛔ Empfänger auf der Sperrliste. Nicht senden.").color(RED));
                    }
                    let editable = d.state == DraftState::Entwurf;
                    ui.add_enabled_ui(editable, |ui| {
                        ui.label(RichText::new("Betreff").color(MUTED));
                        ch |= ui.add(egui::TextEdit::singleline(&mut d.subject).desired_width(f32::INFINITY)).changed();
                        ui.label(RichText::new("Text").color(MUTED));
                        ch |= ui.add(egui::TextEdit::multiline(&mut d.body).desired_rows(14).desired_width(f32::INFINITY)).changed();
                    });
                    ui.horizontal_wrapped(|ui| {
                        ui.label(RichText::new("Anhänge").color(MUTED));
                        if d.attachments.is_empty() {
                            ui.label(RichText::new("keine (in Schritt 1 Dateien ins Fenster ziehen)").color(MUTED));
                        }
                        for a in &d.attachments {
                            let ok = std::path::Path::new(a).exists();
                            chip(ui, &format!("📎 {}", std::path::Path::new(a).file_name().map(|f| f.to_string_lossy().to_string()).unwrap_or(a.clone())), if ok { ACCENT } else { ORANGE });
                        }
                    });
                    ui.separator();
                    ui.horizontal_wrapped(|ui| match d.state {
                        DraftState::Entwurf => {
                            if !blocked && primary(ui, "✔ Freigeben").on_hover_text("Du bestätigst: Dieser Text darf so raus.").clicked() {
                                action = Some((d.id, "approve"));
                            }
                            if let Some(secs) = personalizing {
                                spinner_line(ui, "AI schreibt", secs);
                            } else if ui
                                .add_enabled(writing_ready, egui::Button::new("✨ Mit AI personalisieren"))
                                .on_hover_text("Schneidet den Text auf Organisation, Abteilung und offene Stelle zu. Fakten zum Kandidaten bleiben unverändert.")
                                .clicked()
                            {
                                action = Some((d.id, "personalize"));
                            }
                            if ui.button("Verwerfen").clicked() {
                                action = Some((d.id, "discard"));
                            }
                        }
                        DraftState::Freigegeben => {
                            if primary(ui, "Als Outlook-Entwurf exportieren").on_hover_text("Speichert eine .eml-Datei. Doppelklick öffnet sie in Outlook als Entwurf mit Anhängen.").clicked() {
                                action = Some((d.id, "export"));
                            }
                            if ui.button("Freigabe zurücknehmen").clicked() {
                                action = Some((d.id, "unapprove"));
                            }
                        }
                        DraftState::Exportiert => {
                            if primary(ui, "Ich habe gesendet").on_hover_text("Dokumentiert den Versand und legt automatisch eine Wiedervorlage an.").clicked() {
                                action = Some((d.id, "sent"));
                            }
                            if ui.button("Erneut exportieren").clicked() {
                                action = Some((d.id, "export"));
                            }
                        }
                        DraftState::Versendet => {
                            ui.label(RichText::new(format!("✔ versendet (freigegeben am {})", d.approved_on)).color(GREEN));
                        }
                        DraftState::Verworfen => {}
                    });
                });
            } else {
                card(&mut cols[1], |ui| {
                    hint(ui, "Wähle links einen Entwurf aus.");
                });
            }
        });
        if ch {
            self.changed();
        }
        if let Some((id, what)) = action {
            self.draft_action(&ctx, id, what);
        }
        if self.step_done(Page::Anschreiben) {
            self.next_footer(ui, "Weiter zum Nachhalten", Page::Nachhalten);
        }
    }

    fn generate_drafts(&mut self, camp: &Campaign) -> usize {
        let Some(tpl) = self.db.templates.iter().find(|t| t.id == self.template_id).cloned() else { return 0 };
        let org_ids: Vec<u64> = self.db.orgs.iter().filter(|o| o.campaign_ids.contains(&camp.id)).map(|o| o.id).collect();
        let targets: Vec<Contact> = self
            .db
            .contacts
            .iter()
            .filter(|c| org_ids.contains(&c.org_id))
            .filter(|c| c.check != Check::Veraltet && !c.email.is_empty() && !self.db.is_blocked(&c.email))
            .filter(|c| !self.only_verified || c.check == Check::Bestaetigt)
            .filter(|c| !self.db.drafts.iter().any(|d| d.campaign_id == camp.id && d.contact_id == c.id))
            .cloned()
            .collect();
        let n = targets.len();
        for c in targets {
            let id = self.db.new_id();
            let d = Draft {
                id,
                campaign_id: camp.id,
                contact_id: c.id,
                subject: self.db.fill_template(&tpl.subject, camp, &c),
                body: self.db.fill_template(&tpl.body, camp, &c),
                attachments: camp.attachments.clone(),
                state: DraftState::Entwurf,
                created: today(),
                approved_on: String::new(),
            };
            if n > 0 && !self.db.drafts.iter().any(|x| x.id == self.sel_draft) {
                self.sel_draft = id;
            }
            self.db.drafts.push(d);
        }
        self.changed();
        n
    }

    fn draft_action(&mut self, ctx: &egui::Context, id: u64, what: &str) {
        if what == "export_all" {
            let ids: Vec<u64> = self.db.drafts.iter().filter(|d| d.state == DraftState::Freigegeben && d.campaign_id == self.campaign).map(|d| d.id).collect();
            let n = ids.len();
            for i in ids {
                self.export_draft(i);
            }
            if n > 0 {
                open_folder(&data_dir().join("Entwürfe"));
            }
            self.notify(ctx, if n == 0 { "Keine freigegebenen Entwürfe".to_string() } else { format!("{n} Outlook-Entwürfe gespeichert") });
            self.changed();
            return;
        }
        let Some(i) = self.db.drafts.iter().position(|d| d.id == id) else { return };
        match what {
            "approve" => {
                self.db.drafts[i].state = DraftState::Freigegeben;
                self.db.drafts[i].approved_on = today();
                // jump to the next open draft for a smooth review flow
                if let Some(next) = self.db.drafts.iter().find(|d| d.campaign_id == self.campaign && d.state == DraftState::Entwurf) {
                    self.sel_draft = next.id;
                }
                self.notify(ctx, "Freigegeben");
            }
            "unapprove" => {
                self.db.drafts[i].state = DraftState::Entwurf;
                self.db.drafts[i].approved_on.clear();
            }
            "discard" => self.db.drafts[i].state = DraftState::Verworfen,
            "personalize" => {
                let d = self.db.drafts[i].clone();
                let c = self.db.contact(d.contact_id).cloned().unwrap_or_default();
                let org = self.db.org(c.org_id).cloned().unwrap_or_default();
                let jobs: Vec<String> = self.db.jobs.iter().filter(|j| j.org_id == org.id && j.active).map(|j| j.title.clone()).collect();
                let camp = self.db.campaign(d.campaign_id).cloned().unwrap_or_default();
                let lang = self.db.profile(camp.profile_id).map(|p| p.language.clone()).unwrap_or_else(|| "Deutsch".into());
                let prompt = format!(
                    "Überarbeite dieses Anschreiben, damit es persönlicher auf die Organisation und die Stelle eingeht. Regeln: Sprache {lang}. Anrede und Grußformel beibehalten. Fakten zum Kandidaten nicht verändern oder ergänzen. Nichts erfinden, was nicht unten steht. Höchstens 180 Wörter. Sachlich, höflich, ohne Floskeln.\n\nOrganisation: {} in {} (Abteilung: {})\nEmpfänger: {}, {}\nOffene Stellen dort: {}\nGesuchte Position: {}\n\nBetreff: {}\nText:\n{}\n\nAntworte nur mit JSON: {{\"betreff\": \"...\", \"text\": \"...\"}}",
                    org.name, org.city, org.department, c.full_name(), c.role, if jobs.is_empty() { "keine bekannt".to_string() } else { jobs.join(", ") }, camp.position, d.subject, d.body
                );
                self.start_ai(ctx, JobKind::Personalize(id), Role::Writing, "Du schreibst professionelle, kurze Bewerbungsanschreiben für eine Personalvermittlung.".into(), prompt, false, 1500);
                return;
            }
            "export" => {
                let msg = self.export_draft(id);
                open_folder(&data_dir().join("Entwürfe"));
                self.notify(ctx, msg);
            }
            "sent" => {
                let d = self.db.drafts[i].clone();
                self.db.drafts[i].state = DraftState::Versendet;
                let org_id = self.db.contact(d.contact_id).map(|c| c.org_id).unwrap_or(0);
                let days = self.db.campaign(d.campaign_id).and_then(|c| self.db.profile(c.profile_id)).map(|p| p.followup_days).unwrap_or(10);
                let aid = self.db.new_id();
                self.db.activities.push(Activity { id: aid, contact_id: d.contact_id, org_id, campaign_id: d.campaign_id, date: today(), kind: "E-Mail versendet".into(), note: d.subject.clone() });
                let fid = self.db.new_id();
                self.db.followups.push(FollowUp { id: fid, contact_id: d.contact_id, campaign_id: d.campaign_id, due: add_days(&today(), days), note: "Nachfassen, falls keine Antwort".into(), done: false });
                self.notify(ctx, format!("Dokumentiert. Wiedervorlage in {days} Tagen angelegt."));
            }
            _ => {}
        }
        self.changed();
    }

    fn export_draft(&mut self, id: u64) -> String {
        let Some(i) = self.db.drafts.iter().position(|d| d.id == id) else { return "nicht gefunden".into() };
        let d = self.db.drafts[i].clone();
        let c = self.db.contact(d.contact_id).cloned().unwrap_or_default();
        let camp_name = self.db.campaign(d.campaign_id).map(|c| c.name.clone()).unwrap_or_default();
        let from = if self.db.settings.sender_email.is_empty() { String::new() } else { format!("{} <{}>", self.db.settings.sender_name, self.db.settings.sender_email) };
        let (eml, missing) = build_eml(&from, &c.email, &d.subject, &d.body, &d.attachments);
        let dir = data_dir().join("Entwürfe").join(safe_file_name(&camp_name));
        let _ = std::fs::create_dir_all(&dir);
        let path = dir.join(format!("{}_{}.eml", safe_file_name(&self.db.org_name(c.org_id)), safe_file_name(&c.full_name())));
        match std::fs::write(&path, eml) {
            Ok(_) => {
                self.db.drafts[i].state = DraftState::Exportiert;
                let aid = self.db.new_id();
                self.db.activities.push(Activity { id: aid, contact_id: c.id, org_id: c.org_id, campaign_id: d.campaign_id, date: today(), kind: "Outlook-Entwurf erstellt".into(), note: d.subject });
                if missing.is_empty() {
                    "Als Outlook-Entwurf gespeichert. Doppelklick öffnet ihn in Outlook.".into()
                } else {
                    format!("Gespeichert, aber {} Anhang/Anhänge nicht gefunden.", missing.len())
                }
            }
            Err(e) => format!("Fehler: {e}"),
        }
    }

    // ======================= 5 NACHHALTEN =======================

    pub(crate) fn page_followup(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        self.guide(
            ui,
            "Dranbleiben, ohne den Überblick zu verlieren",
            "Nach jedem Versand legt die App automatisch eine Wiedervorlage an. Antworten fügst du rechts ein: Die App findet den passenden Kontakt, die AI schlägt eine Einordnung vor, und du bestätigst sie mit einem Klick.",
            &["Fällige Wiedervorlagen abarbeiten", "Antwort einfügen", "Einordnung bestätigen"],
        );
        let t = today();
        let mut ch = false;
        let mut jump = None;
        let mut add = false;
        let mut outcome: Option<(usize, String)> = None;
        let mut classify: Option<u64> = None;
        let now = ctx.input(|i| i.time);
        let writing_ready = self.engine_ready(self.role_provider(Role::Writing));
        ui.columns(2, |cols| {
            card(&mut cols[0], |ui| {
                section(ui, "Wiedervorlagen");
                let mut list: Vec<usize> = (0..self.db.followups.len()).collect();
                list.sort_by(|a, b| (self.db.followups[*a].done, &self.db.followups[*a].due).cmp(&(self.db.followups[*b].done, &self.db.followups[*b].due)));
                if list.is_empty() {
                    hint(ui, "Noch keine. Sie entstehen automatisch, wenn du ein Anschreiben als gesendet markierst.");
                }
                for i in list.into_iter().take(40) {
                    let (cid, due, done) = {
                        let f = &self.db.followups[i];
                        (f.contact_id, f.due.clone(), f.done)
                    };
                    let overdue = !done && due <= t;
                    let name = self.db.contact_name(cid);
                    let org = self.db.contact(cid).map(|c| self.db.org_name(c.org_id)).unwrap_or_default();
                    let f = &mut self.db.followups[i];
                    ui.horizontal(|ui| {
                        ch |= ui.checkbox(&mut f.done, "").on_hover_text("erledigt").changed();
                        chip(ui, &due, if done { MUTED } else if overdue { RED } else { ACCENT });
                        ui.vertical(|ui| {
                            ui.spacing_mut().item_spacing.y = 0.0;
                            if ui.link(b(&name).color(if done { MUTED } else { TEXT })).clicked() {
                                jump = Some(cid);
                            }
                            ui.label(RichText::new(format!("{org} · {}", f.note)).size(12.5).color(MUTED));
                        });
                    });
                }
            });
            card(&mut cols[1], |ui| {
                section(ui, "Rückmeldungen");
                egui::Grid::new("reply_form").num_columns(2).spacing([12.0, 7.0]).show(ui, |ui| {
                    field_hint(ui, "Von", &mut self.reply_from, "absender@organisation.example", "Absenderadresse der Antwort");
                    field_hint(ui, "Betreff", &mut self.reply_subject, "AW: …", "");
                });
                ui.add(egui::TextEdit::multiline(&mut self.reply_body).desired_rows(3).desired_width(f32::INFINITY).hint_text("Text der Antwort einfügen"));
                if primary(ui, "Erfassen").clicked() && !self.reply_from.trim().is_empty() {
                    add = true;
                }
                ui.separator();
                let contacts: Vec<(u64, String)> = self.db.contacts.iter().map(|c| (c.id, format!("{} · {}", c.full_name(), self.db.org_name(c.org_id)))).collect();
                let n = self.db.replies.len();
                if n == 0 {
                    hint(ui, "Noch keine Rückmeldungen.");
                }
                for i in (0..n).rev() {
                    let suggestion = suggest_contact(&self.db, &self.db.replies[i].from);
                    let rid = self.db.replies[i].id;
                    let classifying = self.job_elapsed(JobKind::Classify(rid), now);
                    let r = &mut self.db.replies[i];
                    egui::Frame::new().stroke(Stroke::new(1.0, BORDER)).corner_radius(CornerRadius::same(10)).inner_margin(Margin::same(10)).show(ui, |ui| {
                        ui.set_min_width(ui.available_width());
                        ui.horizontal_wrapped(|ui| {
                            ui.label(RichText::new(&r.received).color(MUTED).size(12.5));
                            ui.label(b(&r.subject));
                            if !r.outcome.is_empty() {
                                chip(ui, &r.outcome, outcome_color(&r.outcome));
                            }
                        });
                        ui.label(RichText::new(&r.from).color(MUTED).size(12.5));
                        ui.label(&r.body);
                        ui.horizontal_wrapped(|ui| {
                            ui.label(RichText::new("Kontakt").color(MUTED));
                            if r.contact_id == 0 {
                                if let Some(s) = suggestion {
                                    let name = contacts.iter().find(|c| c.0 == s).map(|c| c.1.clone()).unwrap_or_default();
                                    if ui.button(format!("Vorschlag: {name} ✔")).clicked() {
                                        r.contact_id = s;
                                        ch = true;
                                    }
                                }
                            }
                            let cur = contacts.iter().find(|c| c.0 == r.contact_id).map(|c| c.1.clone()).unwrap_or_else(|| "nicht zugeordnet".into());
                            egui::ComboBox::from_id_salt(("rc", r.id)).selected_text(cur).width(230.0).show_ui(ui, |ui| {
                                for (id, nme) in &contacts {
                                    ch |= ui.selectable_value(&mut r.contact_id, *id, nme).changed();
                                }
                            });
                        });
                        if r.outcome.is_empty() {
                            let (sugg, why) = r.ai_hint.split_once('|').map(|(a, b)| (a.to_string(), b.to_string())).unwrap_or_default();
                            if !sugg.is_empty() || !why.is_empty() {
                                ui.horizontal_wrapped(|ui| {
                                    chip(ui, &format!("AI-Vorschlag: {sugg}"), outcome_color(&sugg));
                                    ui.label(RichText::new(why).size(12.5).color(MUTED));
                                });
                            }
                            ui.horizontal_wrapped(|ui| {
                                for o in ["Interesse", "Rückfrage", "Absage", "Abwesenheit", "Widerspruch"] {
                                    let txt = if o == sugg { RichText::new(format!("{o} ✔")).family(bold_family()).color(outcome_color(o)) } else { RichText::new(o) };
                                    if ui.add_enabled(r.contact_id != 0, egui::Button::new(txt)).clicked() {
                                        outcome = Some((i, o.to_string()));
                                    }
                                }
                                if let Some(secs) = classifying {
                                    spinner_line(ui, "AI liest", secs);
                                } else if sugg.is_empty() && ui.add_enabled(writing_ready, egui::Button::new("✨ AI einordnen")).clicked() {
                                    classify = Some(rid);
                                }
                            });
                            if r.contact_id == 0 {
                                hint(ui, "Erst einen Kontakt zuordnen, dann einordnen.");
                            }
                        }
                    });
                    ui.add_space(4.0);
                }
            });
        });
        if ch {
            self.changed();
        }
        if let Some(c) = jump {
            self.sel_contact = c;
            self.db_tab = DbTab::Contacts;
            self.page = Page::Datenbank;
        }
        if add {
            let id = self.db.new_id();
            let from = self.reply_from.trim().to_string();
            let fl = from.to_lowercase();
            let contact_id = self.db.contacts.iter().find(|c| !c.email.is_empty() && fl.contains(&c.email.to_lowercase())).map(|c| c.id).unwrap_or(0);
            self.db.replies.push(Reply { id, received: today(), from, subject: std::mem::take(&mut self.reply_subject), body: std::mem::take(&mut self.reply_body), contact_id, outcome: String::new(), ai_hint: String::new() });
            self.reply_from.clear();
            self.notify(&ctx, if contact_id != 0 { "Erfasst und automatisch zugeordnet" } else { "Erfasst. Bitte Kontakt zuordnen." });
            self.changed();
            if contact_id != 0 && writing_ready {
                classify = Some(id);
            }
        }
        if let Some(rid) = classify {
            if let Some(r) = self.db.replies.iter().find(|r| r.id == rid).cloned() {
                let prompt = format!(
                    "Ordne diese Antwort auf ein Recruiting-Anschreiben ein.\nBetreff: {}\nText: {}\n\nAntworte nur mit JSON: {{\"ergebnis\": \"Interesse\" | \"Rückfrage\" | \"Absage\" | \"Abwesenheit\" | \"Widerspruch\", \"begruendung\": \"ein kurzer Satz\"}}. Widerspruch heißt: die Person will keine weiteren Nachrichten oder verlangt Löschung.",
                    r.subject, r.body
                );
                self.start_ai(&ctx, JobKind::Classify(rid), Role::Writing, String::new(), prompt, false, 300);
            }
        }
        if let Some((i, o)) = outcome {
            let r = self.db.replies[i].clone();
            self.db.replies[i].outcome = o.clone();
            let org_id = self.db.contact(r.contact_id).map(|c| c.org_id).unwrap_or(0);
            let aid = self.db.new_id();
            self.db.activities.push(Activity { id: aid, contact_id: r.contact_id, org_id, campaign_id: self.campaign, date: today(), kind: format!("Rückmeldung: {o}"), note: r.subject.clone() });
            if o != "Abwesenheit" {
                for f in self.db.followups.iter_mut().filter(|f| f.contact_id == r.contact_id && !f.done) {
                    f.done = true;
                }
            }
            match o.as_str() {
                "Interesse" | "Rückfrage" | "Abwesenheit" => {
                    let fid = self.db.new_id();
                    let (days, note) = match o.as_str() {
                        "Interesse" => (2, "Termin abstimmen"),
                        "Rückfrage" => (2, "Rückfrage beantworten"),
                        _ => (14, "Nach Abwesenheit erneut nachfassen"),
                    };
                    self.db.followups.push(FollowUp { id: fid, contact_id: r.contact_id, campaign_id: self.campaign, due: add_days(&today(), days), note: note.into(), done: false });
                }
                "Widerspruch" => {
                    let email = self.db.contact(r.contact_id).map(|c| c.email.to_lowercase()).unwrap_or_default();
                    if !email.is_empty() && !self.db.is_blocked(&email) {
                        self.db.blocklist.push(email);
                    }
                    self.db.privacy_log.push(format!("{}: Widerspruch von Kontakt #{} erfasst, Adresse gesperrt", today(), r.contact_id));
                }
                _ => {}
            }
            self.notify(&ctx, format!("{o} dokumentiert"));
            self.changed();
        }
    }
}

pub(crate) fn outcome_color(o: &str) -> Color32 {
    match o {
        "Interesse" => GREEN,
        "Absage" | "Widerspruch" => RED,
        "Rückfrage" => ACCENT,
        "Abwesenheit" => MUTED,
        _ => ORANGE,
    }
}

pub(crate) fn format_tokens(n: u64) -> String {
    if n >= 1_000_000 {
        format!("{:.1} Mio. Tokens", n as f64 / 1_000_000.0)
    } else if n >= 1000 {
        format!("{:.1} Tsd. Tokens", n as f64 / 1000.0)
    } else {
        format!("{n} Tokens")
    }
}

pub(crate) fn write_export(name: &str, text: String) -> String {
    let dir = data_dir().join("Export");
    let _ = std::fs::create_dir_all(&dir);
    match std::fs::write(dir.join(name), format!("\u{feff}{text}")) {
        Ok(_) => {
            open_folder(&dir);
            format!("Gespeichert: {name}")
        }
        Err(e) => format!("Fehler: {e}"),
    }
}

pub(crate) fn suggest_contact(db: &Db, from: &str) -> Option<u64> {
    let f = from.to_lowercase();
    if let Some(c) = db.contacts.iter().find(|c| !c.email.is_empty() && f.contains(&c.email.to_lowercase())) {
        return Some(c.id);
    }
    let d = domain_of(f.trim_end_matches('>'));
    if d.is_empty() {
        return None;
    }
    db.contacts.iter().find(|c| domain_of(&c.email) == d).map(|c| c.id)
}

/// The full profile editor (used in step 1 and in settings).
pub(crate) fn profile_form(ui: &mut egui::Ui, p: &mut Profile) -> bool {
    let mut ch = false;
    egui::Grid::new(("profile_form", p.id)).num_columns(2).spacing([12.0, 7.0]).show(ui, |ui| {
        ch |= field(ui, "Name", &mut p.name);
        ch |= field(ui, "Branche", &mut p.industry);
        ch |= field_hint(ui, "Organisationstyp", &mut p.org_type, "Klinik, Hotel, Softwarefirma …", "Welche Art von Organisation wird gesucht?");
        ch |= field_hint(ui, "Abteilung / Spezialisierung", &mut p.specialization, "Gefäßchirurgie, Küche, Rust …", "Woran erkennt man passende Organisationen?");
        ch |= field_hint(ui, "Ansprechpartner (Rollen)", &mut p.roles, "Personalleitung, Chefarzt, Sekretariat", "Kommagetrennt. Diese Rollen sucht die Recherche.");
        ch |= field(ui, "Land", &mut p.country);
        ch |= field(ui, "Region", &mut p.region);
        ch |= field(ui, "Sprache", &mut p.language);
        ui.label(RichText::new("Anrede").color(MUTED));
        egui::ComboBox::from_id_salt(("sal", p.id)).selected_text(p.salutation.label()).show_ui(ui, |ui| {
            for s in Salutation::ALL {
                ch |= ui.selectable_value(&mut p.salutation, s, s.label()).changed();
            }
        });
        ui.end_row();
        ch |= field(ui, "Datenschutzregime", &mut p.privacy_regime);
        ui.label(RichText::new("Löschfrist (Tage)").color(MUTED));
        ch |= ui.add(egui::DragValue::new(&mut p.retention_days).range(30..=3650)).changed();
        ui.end_row();
        ui.label(RichText::new("Wiedervorlage nach (Tagen)").color(MUTED));
        ch |= ui.add(egui::DragValue::new(&mut p.followup_days).range(1..=90)).changed();
        ui.end_row();
        ch |= field(ui, "Suchbegriffe", &mut p.search_terms);
        ch |= field(ui, "Quellentypen", &mut p.source_types);
    });
    ch
}

#[allow(dead_code)]
fn _provider_used(p: Provider) -> &'static str {
    p.short()
}
