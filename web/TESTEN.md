# Recruiter Pro im Browser testen (Windows)

Eine einzige Datei, keine Installation: `Recruiter-Pro.html`. Alle Daten bleiben im Browser auf deinem Computer. Es wird nichts automatisch versendet.

## In vier Schritten

1. **Datei herunterladen:** [Recruiter-Pro.html herunterladen](https://github.com/MediaPublishing/recruiter-pro/releases/latest/download/Recruiter-Pro.html). Der Link lädt immer die neueste Version. Die Datei landet in „Downloads“; am besten nach „Dokumente“ verschieben.
2. **Öffnen:** Doppelklick. Sie öffnet sich in Edge oder Chrome. Tipp: als Lesezeichen speichern.
3. **Einrichten:** Links auf „Einstellungen“. Voreingestellt ist „Mein bestehendes Abo“. Dort wählen, welches Abo du hast (Claude, ChatGPT, Gemini oder Perplexity), „Speichern“. Mit „Abo-Seite öffnen“ prüfen, ob du dort im Browser angemeldet bist. Kein neues Konto und kein Schlüssel nötig.
4. **Erster Testlauf:** „Neue Suche“, Branche „Medizin: Kliniken & Krankenhäuser“, Fachrichtung „Gefäßchirurgie“, Land Deutschland, bei den Bundesländern „Keine“ und dann nur **ein** Bundesland anhaken, Gründlichkeit „Schnell“, „Suche starten“.

Danach erscheint für jeden Suchauftrag ein Fenster mit drei Schritten:

1. „Auftrag kopieren und … öffnen“ klicken. Dein AI-Abo öffnet sich in einem zweiten Tab.
2. Dort einfügen (Strg+V) und absenden. Warten, bis die Antwort ganz fertig ist.
3. Die ganze Antwort mit dem Kopieren-Symbol unter der Antwort kopieren, im Recruiter-Pro-Tab einfügen, „Antwort übernehmen“.

Pro Bundesland ein Auftrag für die Kliniken, danach ein Auftrag je fünf Kliniken für die Ansprechpartner. „Später weitermachen“ hält die Suche an; unter „Gespeicherte Suchen“ geht es mit „Fortsetzen“ weiter.

## Ganz automatisch (optional, mit API-Schlüssel)

Wer nicht kopieren möchte, wählt unter „Einstellungen“ einen Anbieter mit API-Schlüssel: Claude, ChatGPT, Gemini oder OpenRouter. Den Schlüssel gibt es beim jeweiligen Anbieter (der Link steht neben dem Feld). Gemini hat ein Gratis-Kontingent mit einem normalen Google-Konto. Bei Claude, ChatGPT und OpenRouter ein kleines Guthaben aufladen und ein Ausgabenlimit setzen. Schlüssel einfügen, „Verbindung testen“, „Speichern“. Danach läuft die Suche ohne Zutun, Kosten stehen im Fortschrittsfeld.

## Ergebnis prüfen

- Zehn Zeilen stichprobenartig über „Quelle ↗“ gegen die Klinikseite prüfen: Stimmt der Name, steht die E-Mail-Adresse wirklich dort?
- Fehlen Kliniken, die du kennst? Dann „Weitere Organisationen suchen“ klicken und vergleichen.
- Oben rechts „Excel“ herunterladen und öffnen.

Kennzeichnungen: **✓ belegt** = Adresse steht wörtlich auf der Quelle. **⚠ prüfen** = kein wörtlicher Beleg oder fremde Domain, vor Verwendung nachsehen. **nicht gefunden** = die AI hat nichts gefunden und nichts ergänzt.

## Wenn etwas nicht klappt

| Meldung | Lösung |
|---|---|
| „In dieser Antwort steht kein lesbares Ergebnis“ (Abo-Modus) | Warten, bis die AI fertig ist, dann die ganze Antwort mit dem Kopieren-Symbol kopieren. Notfalls in der AI nachschreiben: „Bitte gib das Ergebnis als JSON-Codeblock aus.“ |
| Kopieren klappt nicht | Im Fenster „Auftrag ansehen“ öffnen, Text markieren, Strg+C |
| „Schlüssel ungültig“ | Schlüssel neu kopieren, ohne Leerzeichen einfügen |
| „Keine Verbindung zum AI-Anbieter“ | Internet prüfen; im Firmennetz kann eine Firewall den Anbieter sperren |
| Guthaben- oder Limit-Fehler | Beim Anbieter Guthaben aufladen |
| Suche unterbrochen (Tab geschlossen) | Datei wieder öffnen, „Gespeicherte Suchen“ → „Öffnen“ → „Fortsetzen“ |

## Anleitung für deinen AI-Agenten (zum Kopieren)

> Hilf mir, die lokale Web-App „Recruiter Pro“ zu testen. Sie ist eine einzelne Datei `Recruiter-Pro.html` (Download: https://github.com/MediaPublishing/recruiter-pro/releases/latest/download/Recruiter-Pro.html), die ich im Browser (Edge oder Chrome) per Doppelklick öffne; sie braucht keine Installation und keinen Server.
>
> 1. Führe mich Schritt für Schritt durch: Datei herunterladen und öffnen, unter „Einstellungen“ „Mein bestehendes Abo“ lassen, mein Abo (Claude, ChatGPT, Gemini oder Perplexity) wählen und speichern.
> 2. Dann ein kleiner Testlauf: „Neue Suche“, Branche „Medizin: Kliniken & Krankenhäuser“, Fachrichtung „Gefäßchirurgie“, Deutschland, nur ein Bundesland, Gründlichkeit „Schnell“, „Suche starten“. Erkläre mir beim ersten Auftragsfenster die drei Schritte: kopieren und öffnen, im AI-Tab einfügen und absenden, ganze Antwort zurückkopieren und übernehmen.
> 3. Wenn ich später einen API-Schlüssel nutzen möchte: Den gebe ich nur in die App ein, niemals in diesen Chat. Frag mich nicht danach.
> 4. Wenn die Liste fertig ist, exportiere ich sie als Excel und gebe sie dir. Prüfe dann mit mir zehn Zeilen: Öffne die angegebene Quelle und kontrolliere, ob Klinik, Abteilung, Chefarzt und E-Mail-Adressen dort wirklich stehen. Notiere pro Zeile „stimmt“, „veraltet“ oder „falsch“.
> 5. Schreib mir am Ende eine kurze Rückmeldung mit: Anzahl gefundener Kliniken, ob bekannte Kliniken fehlen, Trefferquote der zehn geprüften Zeilen, wie viele Aufträge nötig waren, Fehlermeldungen und was bei der Bedienung unklar war.
>
> Ändere nichts an der Datei selbst und versende keine E-Mails an Kliniken.

## Datenschutz

Gesammelt werden dienstliche Kontaktdaten aus öffentlichen Quellen. Vor dem produktiven Einsatz Rechtsgrundlage und Regeln zur E-Mail-Ansprache (DSGVO, UWG) mit dem Datenschutzbeauftragten klären. Keine Bewerberdaten in die Suchfelder eintragen. Im Abo-Modus gelten die Datenschutzeinstellungen deines AI-Abos.
