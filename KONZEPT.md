# Recruiter Pro: Produktkonzept Version 2

## 1. Ziel und Prinzipien

Recruiter Pro ist eine Desktop-App für Personalvermittler, die Zielorganisationen recherchieren, Ansprechpartner pflegen, offene Stellen erfassen und personalisierte Erstansprachen vorbereiten. Sie funktioniert für jede Branche, jede Spezialisierung und jedes Land, weil alle fachlichen Annahmen in einer Zielgruppe liegen und nicht im Code. Version 2 holt die AI direkt in die App und führt Schritt für Schritt durch den Ablauf.

- Mensch gibt frei: Die App versendet nichts. Jeder Entwurf wird einzeln freigegeben und verlässt die App nur als Outlook-Entwurf.
- Jede Angabe hat eine Herkunft: Quelle, Prüfstatus und Prüfdatum an jeder Organisation und jedem Kontakt.
- Nichts landet ungesehen in der Datenbank: Recherche-Ergebnisse werden erst angezeigt, dann übernommen.
- Lokal zuerst: Daten liegen in einer lokalen Datei, ohne Server und Konto.
- Geführt statt kompliziert: fünf Schritte, je Seite eine kurze Anleitung und ein klarer nächster Schritt.

## 2. Der geführte Ablauf

1. Auftrag: Position und Kurzprofil, Zielgruppe in einem Satz (die AI macht daraus ein vollständiges Profil), Unterlagen per Drag & Drop.
2. Recherche: Die gewählte Engine sucht im Web nach Organisationen, Ansprechpartnern und Stellen, jede Zeile mit Quelle. Treffer werden markiert (neu, bekannt, unsicher, gesperrt) und nach Durchsicht übernommen.
3. Prüfen & Abgleichen: Stichprobe mit Fortschrittsanzeige, AI-Nachprüfung einzelner Kontakte gegen aktuelle Quellen mit Korrekturvorschlag, Dubletten zusammenführen, CRM per CSV abgleichen.
4. Anschreiben: Entwürfe aus Vorlagen, optional mit AI personalisiert (ohne Fakten zum Kandidaten zu verändern), Freigabe, Export als Outlook-Entwurf mit Anhängen.
5. Nachhalten: Wiedervorlagen entstehen automatisch beim Versand. Antworten werden einem Kontakt zugeordnet, die AI schlägt eine Einordnung vor, du bestätigst. Ein Widerspruch sperrt die Adresse.

## 3. AI-Engines

- Wählbar: Claude (Anthropic), ChatGPT (OpenAI), Gemini (Google), Perplexity und jede OpenAI-kompatible Schnittstelle (z. B. lokal mit Ollama oder LM Studio).
- Zwei Rollen: eine Engine für Recherche und Prüfung (braucht Websuche) und eine fürs Schreiben und Einordnen. Beide frei kombinierbar.
- Schlüssel liegen getrennt von der Datenbank in einer nur für den Nutzer lesbaren Datei oder kommen aus Umgebungsvariablen.
- Verbindungstest, Modellliste vom Anbieter und Tokenzähler mit Warnschwelle.
- Alternative ohne Schlüssel: Auftrag kopieren, im eigenen AI-Abo ausführen, Antwort einfügen. Der Rest des Ablaufs bleibt gleich.

## 4. Zielgruppe (Branchenprofil)

- Organisationstyp, Abteilung oder Spezialisierung
- Zielrollen der Ansprechpartner
- Land, Region, Sprache und Anrede-Konvention
- Datenschutzregime und Löschfrist, Tage bis zur Wiedervorlage
- Suchbegriffe und typische Quellen

## 5. Systemunabhängigkeit

- Eine einzige native Programmdatei für Windows, macOS und Linux, ohne Laufzeitumgebung.
- Eigene Schrift (Inter) eingebettet, damit die App überall gleich aussieht.
- Verschlüsselte Verbindungen mit eingebauten Zertifikaten, unabhängig vom Betriebssystem.
- Dateien per Drag & Drop statt systemabhängiger Dialoge, Daten im üblichen Programmdatenordner des jeweiligen Systems.

## 6. Ausbaustufen

- Stufe 3, Integrationen: direkte CRM-Anbindung per API (Zoho, HubSpot, Salesforce), Entwürfe direkt im Postfach über Microsoft 365. Jeder schreibende Zugriff bleibt bestätigungspflichtig.
- Stufe 4, Routine: regelmäßige Nachprüfung bestehender Kontakte und Hinweise auf neue Stellen.

## 7. Risiken und Datenschutz

- Datenqualität: AI-Recherche kann Angaben erfinden oder veraltete Quellen nutzen. Gegenmittel: Quellenpflicht, Durchsicht vor Übernahme, Stichprobe, AI-Nachprüfung.
- Rechtsgrundlage: Kaltansprache per Mail ist je nach Land unterschiedlich geregelt, in Deutschland neben der DSGVO auch durch das UWG. Vor dem ersten Versand klären. Die App ersetzt keine Rechtsberatung.
- Datenweitergabe an Engines: Nur Organisationsnamen, Funktionen, dienstliche Kontaktdaten und Entwurfstexte. Lebensläufe und Anhänge verlassen den Computer nie.
- Betroffenenrechte: Auskunft, Löschung und Widerspruch pro Kontakt. Widersprüche landen auf der Sperrliste.

## 8. Laufende Kosten (qualitativ)

- App: keine Server, keine Abos.
- AI: nutzungsabhängig direkt beim Anbieter, steuerbar über Gebietsgröße und Anzahl Organisationen je Lauf. Ohne Schlüssel reicht ein bestehendes AI-Abo.

## 9. Plattform: Browser-Version für Windows (Stand Dezember 2026)

Rückmeldung aus der Praxis: Der Hauptnutzer arbeitet auf einem Windows-Laptop, möchte keinen Quellcode und kein GitHub und wünscht sich eine einfache, browserbasierte Lösung. Verglichen:

| Variante | Für den Nutzer | Aufwand und Betrieb | Daten |
|---|---|---|---|
| Einzelne HTML-Datei (gewählt) | Doppelklick, öffnet in Edge oder Chrome, nichts installieren | Kein Server, keine Wartung, Updates = neue Datei schicken | Bleiben im Browser des Nutzers |
| Gehostete Web-App | Link öffnen, Login | Server, Anmeldung, Schlüsselverwaltung, AV-Vertrag, laufende Pflege | Liegen auf einem Server |
| Windows-Programm (.exe) | Herunterladen, SmartScreen-Warnung bestätigen | Code-Signatur für Windows nötig, sonst Warnmeldungen | Lokal |

Entscheidung: Für den Machbarkeitsnachweis die einzelne HTML-Datei `web/Recruiter-Pro.html`. Sie spricht Claude oder ChatGPT direkt aus dem Browser an (beide erlauben das, geprüft), speichert alles im Browser und exportiert Excel und CSV ohne Fremdbibliothek. Die gehostete Web-App wird erst sinnvoll, wenn Zoho CRM und Microsoft 365 angebunden werden, weil deren Anmeldung (OAuth) einen Server braucht.

Umfang der Browser-Version, genau nach dem gewünschten Ablauf:

1. Branche (Vorlage) und Fachrichtung eingeben, Land (Deutschland, Österreich, Schweiz oder frei) und Regionen wählen, starten.
2. Phase 1: Organisationen mit passender Abteilung Region für Region suchen, in mehreren Durchgängen; jeder weitere Durchgang kennt die bisherigen Treffer und sucht gezielt nach fehlenden. Dubletten werden zusammengeführt.
3. Phase 2: Je Organisation Leitung, Sekretariat und Personalabteilung mit E-Mail, Telefon, Quelle und wörtlichem Zitat.
4. Prüfung in der App: Eine Adresse gilt nur als belegt, wenn sie im Zitat steht und die Quelle angegeben ist. Fremde Domains und fehlende Belege werden als „prüfen“ markiert, fehlende Adressen als „nicht gefunden“. Adressen nach Mustern zu bilden ist der AI ausdrücklich verboten.
5. Liste mit Filter, Detailansicht zum Korrigieren („von Hand“), Export als Excel und CSV mit Prüfstatus-Spalten, E-Mail-Entwurf im eigenen Mailprogramm (sendet nie selbst).
6. Anhalten und Fortsetzen, Protokoll, Verbrauch und Kostenschätzung, gespeicherte Suchen, Sicherung als Datei.

Grenzen: Vollständigkeit lässt sich mit Websuche nicht garantieren, nur annähern. Der API-Schlüssel liegt im Browserspeicher dieses Computers. Während einer Suche muss der Tab geöffnet bleiben.

Nachtrag Abo-Modus: Bestehende Abos (Claude Pro, ChatGPT Plus, Gemini, Perplexity) lassen sich weder technisch noch laut Nutzungsbedingungen direkt an fremde Programme anbinden. Deshalb ist der Abo-Modus voreingestellt: Die App erzeugt jeden Suchauftrag, kopiert ihn in die Zwischenablage und öffnet das Abo im zweiten Tab; die Antwort wird zurückkopiert, geprüft und übernommen. Pro Region ein Auftrag, danach ein Auftrag je fünf Organisationen. Für den automatischen Betrieb gibt es API-Schlüssel für Claude, ChatGPT, Gemini (Gratis-Kontingent) und OpenRouter; alle vier sind aus der lokal geöffneten Datei erreichbar (geprüft mit ungültigem Schlüssel).
