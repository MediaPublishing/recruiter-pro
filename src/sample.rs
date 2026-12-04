use crate::model::*;

fn profile(db: &mut Db, name: &str, industry: &str, org_type: &str, spec: &str, roles: &str, country: &str, region: &str, lang: &str, sal: Salutation, regime: &str, terms: &str, sources: &str) -> u64 {
    let id = db.new_id();
    db.profiles.push(Profile {
        id,
        name: name.into(),
        industry: industry.into(),
        org_type: org_type.into(),
        specialization: spec.into(),
        roles: roles.into(),
        country: country.into(),
        region: region.into(),
        language: lang.into(),
        salutation: sal,
        privacy_regime: regime.into(),
        retention_days: 365,
        followup_days: 10,
        search_terms: terms.into(),
        source_types: sources.into(),
    });
    id
}

pub fn default_templates(db: &mut Db) {
    let id = db.new_id();
    db.templates.push(Template {
        id,
        name: "Initiativvorstellung (Deutsch, formell)".into(),
        language: "Deutsch".into(),
        subject: "Bewerbung: {{position}} für Ihre Abteilung {{abteilung}}".into(),
        body: "{{anrede}},\n\nfür Ihre Abteilung {{abteilung}} in {{ort}} möchte ich Ihnen eine qualifizierte Kandidatin bzw. einen qualifizierten Kandidaten für die Position {{position}} vorstellen.\n\n{{kandidat}}\n\nDie vollständigen Bewerbungsunterlagen finden Sie im Anhang. Gerne stimme ich mit Ihnen einen Termin für ein Kennenlerngespräch ab.\n\nMit freundlichen Grüßen\n{{absender}}\n{{firma}}\n{{signatur}}".into(),
    });
    let id = db.new_id();
    db.templates.push(Template {
        id,
        name: "Bezug auf Stellenanzeige (Deutsch)".into(),
        language: "Deutsch".into(),
        subject: "Ihre Ausschreibung: {{stelle}}".into(),
        body: "{{anrede}},\n\nmit Interesse haben wir Ihre Ausschreibung „{{stelle}}“ bei {{organisation}} gelesen. Wir begleiten aktuell eine passende Persönlichkeit:\n\n{{kandidat}}\n\nDie Unterlagen liegen bei. Ich freue mich auf Ihre Rückmeldung.\n\nMit freundlichen Grüßen\n{{absender}}\n{{firma}}\n{{signatur}}".into(),
    });
    let id = db.new_id();
    db.templates.push(Template {
        id,
        name: "Introduction (English)".into(),
        language: "English".into(),
        subject: "Candidate for {{position}} at {{organisation}}".into(),
        body: "{{anrede}},\n\nI would like to introduce a candidate for the role of {{position}} in your {{abteilung}} team in {{ort}}.\n\n{{kandidat}}\n\nPlease find the full application attached. I would be happy to arrange an introductory call.\n\nKind regards\n{{absender}}\n{{firma}}\n{{signatur}}".into(),
    });
}

pub fn sample_db() -> Db {
    let mut db = Db { version: 1, ..Default::default() };
    db.settings = Settings {
        sender_name: "Alex Beispiel".into(),
        sender_company: "Beispiel Personalberatung".into(),
        sender_email: "kontakt@beispiel-beratung.example".into(),
        signature: "Tel. +49 000 000000".into(),
        ..Default::default()
    };
    default_templates(&mut db);
    let t1 = db.templates[0].id;
    let p_med = profile(&mut db, "Kliniken · Gefäßchirurgie · DE", "Gesundheitswesen", "Klinik", "Gefäßchirurgie",
        "Personalabteilung, Ärztliches Recruiting, Ärztlicher Direktor, Chefarzt, Chefarztsekretariat", "Deutschland", "bundesweit", "Deutsch",
        Salutation::FormalTitel, "DSGVO + UWG", "Gefäßchirurgie, Klinik für Gefäßchirurgie, Weiterbildungsassistent", "Klinikverzeichnisse, Klinik-Websites, Karriereseiten, Stellenportale");
    profile(&mut db, "Softwarefirmen · Rust · CH", "IT / Software", "Softwarefirma", "Rust-Entwicklung",
        "Head of Engineering, CTO, Talent Acquisition", "Schweiz", "Zürich, Bern, Basel", "Deutsch",
        Salutation::Formal, "revDSG", "Rust, Systems Engineer, Backend", "Firmenwebsites, Stellenportale, Handelsregister");
    profile(&mut db, "Hotellerie · Küche · AT", "Gastronomie", "Hotel", "Küche / Küchenchef",
        "Direktion, HR, Küchenchef", "Österreich", "Tirol, Salzburg", "Deutsch",
        Salutation::Formal, "DSGVO", "Koch, Sous-Chef, Saisonstelle", "Hotelverzeichnisse, Karriereseiten");
    profile(&mut db, "Care homes · Nursing · NL", "Pflege", "Pflegeheim", "Pflege",
        "HR Manager, Director of Care, Recruiter", "Niederlande", "Randstad", "English",
        Salutation::Formal, "GDPR / AVG", "verpleegkundige, nurse, zorg", "Directories, career pages, job boards");

    let today = today();
    let cid = db.new_id();
    db.campaigns.push(Campaign {
        id: cid,
        name: "Weiterbildungsassistenz Gefäßchirurgie".into(),
        profile_id: p_med,
        position: "Weiterbildungsassistentin Gefäßchirurgie".into(),
        candidate: "Approbierte Ärztin, 3 Jahre Erfahrung in der Gefäßchirurgie, Deutsch C1, ab sofort verfügbar.".into(),
        attachments: vec!["Lebenslauf.pdf".into(), "Approbation.pdf".into()],
        template_id: t1,
        active: true,
        created: add_days(&today, -12),
    });

    let orgs = [
        ("Klinikum Nordstadt", "Nordstadt", "Niedersachsen", "klinikum-nordstadt.example", Check::Bestaetigt, -5),
        ("Kreiskrankenhaus Talheim", "Talheim", "Bayern", "kkh-talheim.example", Check::Bestaetigt, -9),
        ("Universitätsklinik Weststadt", "Weststadt", "Nordrhein-Westfalen", "uk-weststadt.example", Check::Ungeprueft, 0),
        ("Klinikum Nordstadt gGmbH", "Nordstadt", "Niedersachsen", "www.klinikum-nordstadt.example/karriere", Check::Ungeprueft, 0),
        ("St. Beispiel Hospital", "Seeburg", "Baden-Württemberg", "st-beispiel.example", Check::Veraltet, -200),
        ("Herzzentrum Bergland", "Bergdorf", "Sachsen", "hz-bergland.example", Check::Ungeprueft, 0),
    ];
    let mut org_ids = vec![];
    for (i, (n, c, r, w, chk, d)) in orgs.iter().enumerate() {
        let id = db.new_id();
        db.orgs.push(Organization {
            id,
            name: n.to_string(),
            org_type: "Klinik".into(),
            department: "Gefäßchirurgie".into(),
            city: c.to_string(),
            region: r.to_string(),
            country: "Deutschland".into(),
            website: format!("https://{w}"),
            phone: format!("+49 000 {}0000", i + 1),
            source: format!("https://{w}"),
            check: *chk,
            verified_on: if *d != 0 { add_days(&today, *d) } else { String::new() },
            crm_id: if i == 1 { "ZC-100245".into() } else { String::new() },
            campaign_ids: vec![cid],
            notes: String::new(),
        });
        org_ids.push(id);
    }
    let people = [
        (0, "Dr.", "Maria", "Muster", "f", "Chefärztin Gefäßchirurgie", "m.muster@klinikum-nordstadt.example", Check::Bestaetigt),
        (0, "", "Jonas", "Probe", "m", "Leitung Personalabteilung", "personal@klinikum-nordstadt.example", Check::Bestaetigt),
        (1, "Prof. Dr.", "Lukas", "Exempel", "m", "Chefarzt Gefäßchirurgie", "sekretariat.gefaess@kkh-talheim.example", Check::Bestaetigt),
        (1, "", "Sara", "Vorlage", "f", "Ärztliches Recruiting", "recruiting@kkh-talheim.example", Check::Ungeprueft),
        (2, "Dr.", "Eva", "Platzhalter", "f", "Ärztliche Direktorin", "direktion@uk-weststadt.example", Check::Ungeprueft),
        (4, "Dr.", "Paul", "Altmann", "m", "Chefarzt (Stand 2025)", "p.altmann@st-beispiel.example", Check::Veraltet),
        (5, "", "", "", "", "Chefarztsekretariat", "gefaesschirurgie@hz-bergland.example", Check::Ungeprueft),
    ];
    let mut contact_ids = vec![];
    for (o, t, f, l, g, r, e, chk) in people {
        let id = db.new_id();
        db.contacts.push(Contact {
            id,
            org_id: org_ids[o],
            title: t.into(),
            first_name: f.into(),
            last_name: l.into(),
            gender: g.into(),
            role: r.into(),
            email: e.into(),
            phone: "+49 000 0000-12".into(),
            source: db.orgs[o].source.clone(),
            check: chk,
            verified_on: if chk == Check::Bestaetigt { add_days(&today, -5) } else if chk == Check::Veraltet { add_days(&today, -400) } else { String::new() },
            legal_basis: "Berechtigtes Interesse (Art. 6 Abs. 1 lit. f), dienstliche Kontaktdaten".into(),
            created: if chk == Check::Veraltet { add_days(&today, -400) } else { add_days(&today, -12) },
            crm_id: String::new(),
        });
        contact_ids.push(id);
    }
    for (o, t, u) in [
        (0usize, "Assistenzarzt (m/w/d) Gefäßchirurgie", "karriere"),
        (2, "Weiterbildungsassistent:in Gefäßchirurgie", "jobs"),
        (5, "Facharzt (m/w/d) Gefäß- und Endovaskularchirurgie", "stellen"),
    ] {
        let id = db.new_id();
        let site = db.orgs[o].website.clone();
        db.jobs.push(Job { id, org_id: org_ids[o], title: t.into(), url: format!("{site}/{u}"), found_on: add_days(&today, -3), source: format!("{site}/{u}"), active: true });
    }
    // drafts
    let camp = db.campaigns[0].clone();
    let tpl = db.templates[0].clone();
    for (k, cidx) in [0usize, 2, 4].iter().enumerate() {
        let c = db.contacts.iter().find(|c| c.id == contact_ids[*cidx]).unwrap().clone();
        let id = db.new_id();
        db.drafts.push(Draft {
            id,
            campaign_id: cid,
            contact_id: c.id,
            subject: db.fill_template(&tpl.subject, &camp, &c),
            body: db.fill_template(&tpl.body, &camp, &c),
            attachments: camp.attachments.clone(),
            state: [DraftState::Versendet, DraftState::Freigegeben, DraftState::Entwurf][k],
            created: add_days(&today, -2),
            approved_on: if k < 2 { add_days(&today, -1) } else { String::new() },
        });
    }
    let id = db.new_id();
    db.activities.push(Activity { id, contact_id: contact_ids[0], org_id: org_ids[0], campaign_id: cid, date: add_days(&today, -10), kind: "E-Mail versendet".into(), note: "Erstansprache mit Unterlagen".into() });
    let id = db.new_id();
    db.followups.push(FollowUp { id, contact_id: contact_ids[0], campaign_id: cid, due: today.clone(), note: "Telefonisch nachfassen".into(), done: false });
    let id = db.new_id();
    db.followups.push(FollowUp { id, contact_id: contact_ids[1], campaign_id: cid, due: add_days(&today, 4), note: "Rückfrage zu Arbeitserlaubnis klären".into(), done: false });
    let id = db.new_id();
    db.replies.push(Reply {
        id,
        received: add_days(&today, -1),
        from: "personal@klinikum-nordstadt.example".into(),
        subject: "AW: Bewerbung Weiterbildungsassistentin".into(),
        body: "Vielen Dank, wir melden uns nach Rücksprache mit dem Chefarzt.".into(),
        contact_id: 0,
        outcome: String::new(),
        ai_hint: String::new(),
    });
    db
}

pub fn empty_db() -> Db {
    let mut db = sample_db();
    // keep profiles, templates and settings as starting point, clear everything else
    db.campaigns.clear();
    db.orgs.clear();
    db.contacts.clear();
    db.jobs.clear();
    db.drafts.clear();
    db.activities.clear();
    db.followups.clear();
    db.replies.clear();
    db
}

/// Example result of an in-app research run (fictional data, used for the demo screenshots).
pub const DEMO_RESEARCH: &str = "organisation;ort;region;land;website;abteilung;telefon_zentrale;vorname;nachname;titel;geschlecht;funktion;email;telefon;stelle;stellen_url;quelle
Klinikum Neckarau;Neckarau;Baden-Württemberg;Deutschland;https://klinikum-neckarau.example;Klinik für Gefäßchirurgie;+49 000 1000;Miriam;Muster;Dr.;f;Leitung Ärztliches Recruiting;recruiting@klinikum-neckarau.example;+49 000 1020;Assistenzarzt (m/w/d) Gefäßchirurgie;https://klinikum-neckarau.example/karriere/123;https://klinikum-neckarau.example/team
Klinikum Neckarau;Neckarau;Baden-Württemberg;Deutschland;https://klinikum-neckarau.example;Klinik für Gefäßchirurgie;+49 000 1000;Jonas;Probe;Prof. Dr.;m;Chefarzt Gefäßchirurgie;gefaesschirurgie@klinikum-neckarau.example;+49 000 1101;;;https://klinikum-neckarau.example/gefaesschirurgie
Albtal-Kliniken;Albstadt;Baden-Württemberg;Deutschland;https://albtal-kliniken.example;Gefäß- und Endovaskularchirurgie;+49 000 2000;Lena;Beispiel;;f;Personalreferentin;bewerbung@albtal-kliniken.example;+49 000 2044;;;https://albtal-kliniken.example/karriere
Kreiskrankenhaus Talheim;Talheim;Bayern;Deutschland;https://kkh-talheim.example;Gefäßchirurgie;;Tobias;Test;Dr.;m;Oberarzt Gefäßchirurgie;t.test@kkh-talheim.example;;Weiterbildungsassistent Gefäßchirurgie;https://kkh-talheim.example/jobs/7;https://kkh-talheim.example/team
Schwarzwald-Klinik Hornbach;Hornbach;Baden-Württemberg;Deutschland;https://swk-hornbach.example;Gefäßchirurgie;+49 000 3000;Petra;Platzhalter;;f;Chefarztsekretariat;sekretariat@swk-hornbach.example;;;;unsicher: Seite von 2023 https://swk-hornbach.example/kontakt
";
