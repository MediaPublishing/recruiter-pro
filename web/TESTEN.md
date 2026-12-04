# Recruiter Pro im Browser testen (Windows)

Eine einzige Datei, keine Installation: `Recruiter-Pro.html`. Alle Daten bleiben im Browser auf deinem Computer. Es wird nichts automatisch versendet.

## In fünf Schritten

1. **Datei herunterladen:** [Recruiter-Pro.html herunterladen](https://github.com/MediaPublishing/recruiter-pro/releases/latest/download/Recruiter-Pro.html). Der Link lädt immer die neueste Version. Die Datei landet in „Downloads“; am besten nach „Dokumente“ verschieben.
2. **Öffnen:** Doppelklick. Sie öffnet sich in Edge oder Chrome. Tipp: als Lesezeichen speichern.
3. **AI-Schlüssel anlegen:** Auf [console.anthropic.com](https://console.anthropic.com) anmelden, unter „Billing“ ein kleines Guthaben (z. B. 20 USD) aufladen und ein monatliches Ausgabenlimit setzen, dann unter „API Keys“ einen Schlüssel erstellen und kopieren.
4. **Einrichten:** In der App links auf „Einstellungen“, Anbieter „Claude“, Modell „Claude Sonnet 5.5“, Schlüssel einfügen, „Verbindung testen“. Es muss „✓ Verbindung steht“ erscheinen. Dann „Speichern“.
5. **Erster Testlauf (klein und günstig):** „Neue Suche“, Branche „Medizin: Kliniken & Krankenhäuser“, Fachrichtung „Gefäßchirurgie“, Land Deutschland, bei den Bundesländern „Keine“ und dann nur **ein** Bundesland anhaken, Gründlichkeit „Schnell“, „Suche starten“. Den Tab offen lassen, bis der Balken voll ist.

## Ergebnis prüfen

- Zehn Zeilen stichprobenartig über „Quelle ↗“ gegen die Klinikseite prüfen: Stimmt der Name, steht die E-Mail-Adresse wirklich dort?
- Fehlen Kliniken, die du kennst? Dann „Weitere Organisationen suchen“ klicken und vergleichen.
- Oben rechts „Excel“ herunterladen und öffnen.
- Unten im Fortschrittsfeld stehen Anzahl der Websuchen und die geschätzten Kosten dieses Laufs.

Kennzeichnungen: **✓ belegt** = Adresse steht wörtlich auf der Quelle. **⚠ prüfen** = kein wörtlicher Beleg oder fremde Domain, vor Verwendung nachsehen. **nicht gefunden** = die AI hat nichts gefunden und nichts ergänzt.

## Wenn etwas nicht klappt

| Meldung | Lösung |
|---|---|
| „Schlüssel ungültig (401)“ | Schlüssel neu kopieren, ohne Leerzeichen einfügen |
| „Keine Verbindung zum AI-Anbieter“ | Internet prüfen; im Firmennetz kann eine Firewall `api.anthropic.com` sperren |
| Guthaben- oder Limit-Fehler | In der Anthropic-Konsole Guthaben aufladen |
| Suche unterbrochen (Tab geschlossen) | Datei wieder öffnen, „Gespeicherte Suchen“ → „Öffnen“ → „Fortsetzen“ |

## Anleitung für deinen AI-Agenten (zum Kopieren)

> Hilf mir, die lokale Web-App „Recruiter Pro“ zu testen. Sie ist eine einzelne Datei `Recruiter-Pro.html` (Download: https://github.com/MediaPublishing/recruiter-pro/releases/latest/download/Recruiter-Pro.html), die ich im Browser (Edge oder Chrome) per Doppelklick öffne; sie braucht keine Installation und keinen Server.
>
> 1. Führe mich Schritt für Schritt durch: Datei speichern und öffnen, auf console.anthropic.com ein Guthaben mit Ausgabenlimit einrichten und einen API-Schlüssel erstellen, den Schlüssel in der App unter „Einstellungen“ eintragen und „Verbindung testen“.
> 2. Wichtig: Den API-Schlüssel gebe ich nur in die App ein, niemals in diesen Chat. Frag mich nicht danach.
> 3. Dann ein kleiner Testlauf: „Neue Suche“, Branche „Medizin: Kliniken & Krankenhäuser“, Fachrichtung „Gefäßchirurgie“, Deutschland, nur ein Bundesland, Gründlichkeit „Schnell“, „Suche starten“.
> 4. Wenn die Liste fertig ist, exportiere ich sie als Excel und gebe sie dir. Prüfe dann mit mir zehn Zeilen: Öffne die angegebene Quelle und kontrolliere, ob Klinik, Abteilung, Chefarzt und E-Mail-Adressen dort wirklich stehen. Notiere pro Zeile „stimmt“, „veraltet“ oder „falsch“.
> 5. Schreib mir am Ende eine kurze Rückmeldung mit: Anzahl gefundener Kliniken, ob bekannte Kliniken fehlen, Trefferquote der zehn geprüften Zeilen, Kosten laut App, Fehlermeldungen und was bei der Bedienung unklar war.
>
> Ändere nichts an der Datei selbst und versende keine E-Mails an Kliniken.

## Datenschutz

Gesammelt werden dienstliche Kontaktdaten aus öffentlichen Quellen. Vor dem produktiven Einsatz Rechtsgrundlage und Regeln zur E-Mail-Ansprache (DSGVO, UWG) mit dem Datenschutzbeauftragten klären. Keine Bewerberdaten in die Suchfelder eintragen.
