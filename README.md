<img src="docs/icon.png" width="96" alt="Recruiter Pro Logo">

# Recruiter Pro

Desktop-App für Personalvermittler: Zielorganisationen recherchieren, Ansprechpartner prüfen, Anschreiben freigeben und nachhalten. Für jede Branche und jedes Land, mit AI direkt in der App und einer geführten Oberfläche in fünf Schritten.

![Start](docs/screenshots/start.png)

## Was die App kann

1. **Auftrag**: Position, Kurzprofil und Zielgruppe in einem Satz. Die AI baut daraus ein Branchenprofil (Organisationstyp, Ansprechpartner, Land, Sprache, Anrede, Datenschutzregeln). Unterlagen per Drag & Drop.
2. **Recherche**: Die gewählte Engine sucht im Web nach Organisationen, Kontakten und offenen Stellen, jede Zeile mit Quelle. Treffer werden markiert (neu, bekannt, unsicher, gesperrt) und erst nach Durchsicht übernommen.
3. **Prüfen & Abgleichen**: Stichprobe mit Fortschritt, AI-Nachprüfung einzelner Kontakte mit Korrekturvorschlag, Dubletten zusammenführen, CRM-Abgleich per CSV (Zoho, HubSpot, Salesforce).
4. **Anschreiben**: Entwürfe aus Vorlagen, optional mit AI personalisiert, einzeln freigeben, als Outlook-Entwurf (.eml mit Anhängen) exportieren. Es wird nie automatisch gesendet.
5. **Nachhalten**: automatische Wiedervorlagen, Antworten zuordnen, AI-Vorschlag zur Einordnung, Widerspruch sperrt die Adresse.

Dazu: Datenbank, Datenschutz (Löschfristen, Sperrliste, Auskunft, Protokoll), kontextbezogene Hilfe auf jeder Seite, Beispieldaten zum gefahrlosen Ausprobieren.

## Browser-Version (Windows, ohne Installation)

[Recruiter-Pro.html herunterladen](https://github.com/MediaPublishing/recruiter-pro/releases/latest/download/Recruiter-Pro.html) (Quelle: `web/Recruiter-Pro.html`) ist eine eigenständige Fassung für alle, die nichts installieren wollen: Datei doppelklicken, sie öffnet sich in Edge oder Chrome. Voreingestellt ist der Abo-Modus: Die App kopiert jeden Suchauftrag und öffnet das eigene Claude-, ChatGPT-, Gemini- oder Perplexity-Abo im zweiten Tab, die Antwort wird zurückkopiert. Ganz automatisch geht es mit einem API-Schlüssel von Claude, ChatGPT, Gemini oder OpenRouter. Dann Fachrichtung und Gebiet wählen und „Suche starten“. Ergebnis: Liste mit Organisation, Ort, Region, Abteilung, Leitung, Sekretariat und Personalabteilung samt E-Mail, Prüfstatus und Quelle, exportierbar als Excel und CSV. Alle Daten bleiben im Browser, nichts wird automatisch versendet.

Schritt-für-Schritt-Testanleitung, auch zum Weitergeben an einen AI-Agenten: [web/TESTEN.md](web/TESTEN.md).

Tests (simulierte AI-Antworten, keine Kosten) und Erreichbarkeitsprüfung der Anbieter:

```sh
node web/tests/mock-test.cjs <pfad>/node_modules/playwright-core shots/web
node web/tests/cors-check.cjs <pfad>/node_modules/playwright-core
```

## AI-Engines

Wählbar unter Einstellungen → AI-Engines, getrennt für **Recherche** (braucht Websuche) und **Schreiben**:

| Engine | Websuche | Schlüssel |
|---|---|---|
| Claude (Anthropic) | ja | `ANTHROPIC_API_KEY` oder in der App |
| ChatGPT (OpenAI) | ja | `OPENAI_API_KEY` oder in der App |
| Gemini (Google) | ja | `GEMINI_API_KEY` oder in der App |
| Perplexity | ja | `PERPLEXITY_API_KEY` oder in der App |
| Eigene (OpenAI-kompatibel, z. B. Ollama, LM Studio) | nein | optional |

Schlüssel werden getrennt von der Datenbank in einer nur für den Nutzer lesbaren Datei gespeichert. Ohne Schlüssel funktioniert die Recherche als Alternative über Kopieren und Einfügen in ein bestehendes AI-Abo.

## Screenshots

| | |
|---|---|
| ![Auftrag](docs/screenshots/auftrag.png) | ![Recherche](docs/screenshots/recherche.png) |
| ![Prüfen](docs/screenshots/pruefen.png) | ![Anschreiben](docs/screenshots/anschreiben.png) |
| ![Nachhalten](docs/screenshots/nachhalten.png) | ![Einstellungen](docs/screenshots/einstellungen.png) |
| ![Datenbank](docs/screenshots/datenbank.png) | ![Hilfe](docs/screenshots/hilfe.png) |

Alle Daten in den Screenshots sind frei erfunden.

## Download

Für macOS gibt es unter [Releases](https://github.com/MediaPublishing/recruiter-pro/releases) ein signiertes und notarisiertes DMG (Apple Silicon und Intel). DMG öffnen und Recruiter Pro in den Ordner Programme ziehen.

## Bauen und starten

Voraussetzung: [Rust](https://rustup.rs) (stable).

```sh
cargo run --release
```

Die App ist eine einzelne native Programmdatei für macOS, Windows und Linux. Schrift (Inter, OFL) und TLS-Zertifikate sind eingebettet, damit sie überall gleich aussieht und funktioniert.

Screenshots erzeugen (mit Beispieldaten, ohne Fokus zu stehlen):

```sh
cargo run --release -- --screenshot docs/screenshots/start.png --page start --size 1380x880
```

Seiten: `start`, `auftrag`, `recherche`, `pruefen`, `anschreiben`, `nachhalten`, `datenbank`, `datenschutz`, `einstellungen`, `hilfe`.

Tests: `cargo test`

macOS-Paket (Universal-App, Developer-ID-Signatur, DMG; optional Notarisierung und GitHub-Release):

```sh
packaging/macos.sh
NOTARY_PROFILE=<Profil> PUBLISH=1 packaging/macos.sh
```

## Daten

Lokal im Programmdatenordner des Systems (macOS: `~/Library/Application Support/Recruiter Pro`, Windows: `%APPDATA%\Recruiter Pro`, Linux: `~/.local/share/Recruiter Pro`). Kein Server, kein Konto.

## Aufbau

- `src/main.rs`: Start, Kommandozeilenoptionen
- `src/app.rs`: Zustand, Navigation, Hintergrund-Jobs, Stil
- `src/flow.rs`: Startseite und die fünf Schritte
- `src/data.rs`: Datenbank, Datenschutz, Einstellungen, Hilfe
- `src/ai.rs`: Engine-Anbindung (Anthropic, OpenAI, Gemini, Perplexity, OpenAI-kompatibel)
- `src/model.rs`: Datenmodell, Import, Dubletten, Vorlagen, .eml-Export
- `KONZEPT.md`: Produktkonzept

## Hinweis

Die App ersetzt keine Rechtsberatung. Rechtsgrundlage und Regeln zur Kaltansprache (in Deutschland DSGVO und UWG) vor dem ersten Versand klären.
