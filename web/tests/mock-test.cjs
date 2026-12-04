// Browser-Test der HTML-Version mit simulierten Claude-Antworten (keine echten Kosten).
// Aufruf: node mock-test.cjs <pfad-zu-playwright-core> <ausgabeordner>
const path = require("path");
const fs = require("fs");
const { chromium } = require(process.argv[2]);
const out = process.argv[3];
const html = "file://" + path.resolve(__dirname, "..", "Recruiter-Pro.html");

const ORGS = {
  "Baden-Württemberg": [
    { name: "Klinikum Musterstadt", ort: "Musterstadt", abteilung: "Klinik für Gefäßchirurgie", abteilung_url: "https://www.klinikum-musterstadt.example/gefaesschirurgie", website: "https://www.klinikum-musterstadt.example" },
    { name: "Kreiskrankenhaus Beispielhausen", ort: "Beispielhausen", abteilung: "Sektion Gefäßchirurgie", abteilung_url: "https://kkh-beispielhausen.example/gefaess", website: "https://kkh-beispielhausen.example" },
  ],
  "Bayern": [
    { name: "Universitätsklinikum Testburg", ort: "Testburg", abteilung: "Klinik für Gefäß- und Endovaskularchirurgie", abteilung_url: "https://ukt.example/gefaess", website: "https://ukt.example" },
    { name: "St. Probe Krankenhaus", ort: "Probing", abteilung: "Gefäßzentrum", abteilung_url: "https://st-probe.example/gefaesszentrum", website: "https://st-probe.example" },
  ],
};
const PASS2 = { "Bayern": [{ name: "Helios-freie Fachklinik Nachtrag", ort: "Nachdorf", abteilung: "Gefäßchirurgie", abteilung_url: "https://nachtrag.example/gc", website: "https://nachtrag.example" }] };

function contact(name, dom) {
  const d = dom.replace(/^https?:\/\/(www\.)?/, "");
  if (name.includes("Beispielhausen")) return {
    leitung: { name: "Dr. Lena Beispiel", funktion: "Chefärztin", email: "l.beispiel@" + d, telefon: "07000 1234", quelle: dom + "/team", zitat: "Kontakt: l.beispiel[at]" + d },
    sekretariat: { email: null, telefon: "07000 1235", quelle: dom + "/team", zitat: null },
    personal: { name: "Personalabteilung", email: "bewerbung@andere-traeger.example", telefon: null, quelle: dom + "/karriere", zitat: "bewerbung@andere-traeger.example" },
    stellen: [], hinweis: "Sekretariats-E-Mail nicht veröffentlicht" };
  if (name.includes("Probe")) return {
    leitung: { name: "Prof. Dr. Max Probe", funktion: "Chefarzt", email: "max.probe@" + d, telefon: null, quelle: dom + "/gefaesszentrum", zitat: "Chefarzt Prof. Dr. Max Probe" },
    sekretariat: { email: "gefaess@" + d, telefon: "08000 55", quelle: dom + "/gefaesszentrum", zitat: "Sekretariat: gefaess@" + d },
    personal: { name: "Anna Personal", funktion: "Ärztliches Recruiting", email: "recruiting@" + d, telefon: "08000 66", quelle: dom + "/karriere", zitat: "Ansprechpartnerin Anna Personal, recruiting@" + d },
    stellen: [{ titel: "Assistenzarzt (m/w/d) Gefäßchirurgie", url: dom + "/jobs/123" }], hinweis: "" };
  return {
    leitung: { name: "Dr. med. Test Chef", funktion: "Chefarzt", email: "chef.gc@" + d, telefon: "0100 200", quelle: dom + "/gefaess", zitat: "E-Mail: chef.gc@" + d },
    sekretariat: { name: "Frau Sekretär", email: "sekretariat.gc@" + d, telefon: "0100 201", quelle: dom + "/gefaess", zitat: "sekretariat.gc (at) " + d },
    personal: { name: "Paul Personal", funktion: "Personalreferent", email: "personal@" + d, telefon: "0100 300", quelle: dom + "/karriere", zitat: "Bewerbungen an personal@" + d },
    stellen: [], hinweis: "" };
}

function answer(prompt) {
  if (prompt.startsWith("Antworte nur")) return null;
  if (prompt.includes("Aufgabe: Finde")) {
    const region = Object.keys(ORGS).find(r => prompt.includes(r));
    const pass2 = prompt.includes("Bereits gefunden");
    return { organisationen: pass2 ? (PASS2[region] || []) : ORGS[region], vermutlich_vollstaendig: true, hinweis: "Test" };
  }
  if (prompt.includes('"ergebnisse"')) {
    const lines = [...prompt.matchAll(/^(\d+)\. (.*?), .*?Website: (\S+?);/gm)];
    return { ergebnisse: lines.map(m => ({ nr: +m[1], ...contact(m[2], m[3].replace(/\/$/, "")) })) };
  }
  const name = prompt.match(/^Organisation: (.*?),/m)[1];
  const site = prompt.match(/Website: (\S+)/)[1].replace(/\/$/, "");
  return contact(name, site);
}

(async () => {
  fs.mkdirSync(out, { recursive: true });
  const browser = await chromium.launch({ channel: process.env.PW_CHANNEL || undefined });
  const ctx = await browser.newContext({ viewport: { width: 1440, height: 900 }, acceptDownloads: true, locale: "de-DE" });
  const page = await ctx.newPage();
  const errors = [];
  page.on("pageerror", e => errors.push(e.message));
  const calls = [];
  await page.route("https://api.anthropic.com/**", async route => {
    const req = JSON.parse(route.request().postData());
    const prompt = req.messages[0].content;
    calls.push({ headers: route.request().headers(), tools: (req.tools || []).map(t => t.type) });
    const json = answer(prompt);
    await new Promise(r => setTimeout(r, 150));
    const text = json ? "Recherche erledigt.\n```json\n" + JSON.stringify(json) + "\n```" : "OK";
    await route.fulfill({ status: 200, contentType: "application/json", headers: { "access-control-allow-origin": "*" },
      body: JSON.stringify({ content: [{ type: "text", text }], stop_reason: "end_turn", usage: { input_tokens: 12000, output_tokens: 900, server_tool_use: { web_search_requests: 4 } } }) });
  });

  await page.goto(html);
  await page.screenshot({ path: path.join(out, "1-start.png") });

  // Einstellungen: Schlüssel + Test
  await page.click('[data-view="einstellungen"]');
  await page.screenshot({ path: path.join(out, "2a-einstellungen-abo.png") });
  await page.selectOption("#provider", "anthropic");
  await page.fill("#apiKey", "sk-ant-test");
  await page.click("#testKey");
  await page.waitForSelector("#testResult .b-ok");
  await page.screenshot({ path: path.join(out, "2-einstellungen.png") });

  // Suche
  await page.click('[data-view="suche"]');
  await page.fill("#spec", "Gefäßchirurgie");
  await page.click("#noRegions");
  await page.check('#regions input[value="Baden-Württemberg"]');
  await page.check('#regions input[value="Bayern"]');
  await page.screenshot({ path: path.join(out, "3-suche.png") });
  await page.click("#startBtn");
  await page.waitForFunction(() => document.querySelector("#runText").textContent.includes("abgeschlossen"), null, { timeout: 30000 });
  await page.screenshot({ path: path.join(out, "4-ergebnis.png"), fullPage: true });

  const rows = await page.$$eval("#tbody tr", r => r.length);
  const badges = await page.$$eval("#tbody .badge", b => b.map(x => x.textContent));
  console.log("Zeilen:", rows, "| Badges:", JSON.stringify(badges.reduce((a, b) => (a[b] = (a[b] || 0) + 1, a), {})));
  console.log("Header geprüft:", calls.every(c => c.headers["anthropic-dangerous-direct-browser-access"] === "true"), "Tools:", JSON.stringify(calls[1].tools));

  // Detail
  await page.click('#tbody tr:has-text("Beispielhausen") td:first-child .name');
  await page.screenshot({ path: path.join(out, "5-detail.png") });
  await page.fill('#detailBody input[data-k="sekretariat"][data-f="email"]', "sekretariat@kkh-beispielhausen.example");
  await page.click("#dSave");

  // Exporte
  for (const [btn, name] of [["#exportXlsx", "export.xlsx"], ["#exportCsv", "export.csv"]]) {
    const [dl] = await Promise.all([page.waitForEvent("download"), page.click(btn)]);
    await dl.saveAs(path.join(out, name));
    console.log("Download:", dl.suggestedFilename());
  }
  // Neu laden: Daten bleiben erhalten
  await page.reload();
  await page.click('[data-view="verlauf"]');
  await page.screenshot({ path: path.join(out, "6-verlauf.png") });
  console.log("Verlauf:", (await page.textContent("#histList")).replace(/\s+/g, " ").trim().slice(0, 140));
  // Schmales Fenster
  await page.setViewportSize({ width: 820, height: 1000 });
  await page.click('[data-view="ergebnis"]');
  await page.screenshot({ path: path.join(out, "7-schmal.png") });
  // Abo-Modus: Auftrag kopieren, Antwort einfügen
  await ctx.route(/^https:\/\/(claude\.ai|chatgpt\.com|gemini\.google\.com|www\.perplexity\.ai)\//, r => r.fulfill({ status: 200, contentType: "text/html", body: "<h1>AI-Abo (Test)</h1>" }));
  await page.setViewportSize({ width: 1440, height: 900 });
  await page.click('[data-view="einstellungen"]');
  await page.selectOption("#provider", "abo");
  await page.selectOption("#aboSite", "chatgpt");
  await page.click("#saveSettings");
  await page.click('[data-view="suche"]');
  await page.fill("#spec", "Gefäßchirurgie");
  await page.click("#noRegions");
  await page.check('#regions input[value="Bayern"]');
  await page.selectOption("#depth", "1");
  console.log("Abo-Hinweis:", await page.textContent("#estimate"));
  const before = calls.length;
  await page.click("#startBtn");
  let rounds = 0;
  while (true) {
    const st = await Promise.race([
      page.waitForSelector("#manual[open]", { timeout: 20000 }).then(() => "dialog"),
      page.waitForFunction(() => document.querySelector("#runText").textContent.includes("abgeschlossen"), null, { timeout: 20000 }).then(() => "fertig"),
    ]);
    if (st === "fertig") break;
    const prompt = await page.inputValue("#mPrompt");
    const [popup] = await Promise.all([ctx.waitForEvent("page"), page.click("#mCopy")]);
    if (rounds === 0) {
      await page.fill("#mAnswer", "Ich habe leider nichts gefunden.");
      await page.click("#mOk");
      console.log("Fehlerhinweis bei unlesbarer Antwort:", await page.isVisible("#mErr"));
      await page.screenshot({ path: path.join(out, "8-abo-dialog.png") });
    }
    await page.fill("#mAnswer", "Hier das Ergebnis:\n```json\n" + JSON.stringify(answer(prompt)) + "\n```");
    await page.click("#mOk");
    await popup.close().catch(() => {});
    await page.waitForTimeout(300);
    rounds++;
    if (rounds > 10) throw new Error("zu viele Runden");
  }
  await page.screenshot({ path: path.join(out, "9-abo-ergebnis.png") });
  console.log("Abo-Runden:", rounds, "| API-Aufrufe im Abo-Modus:", calls.length - before, "| Status:", await page.textContent("#runText"), "|", await page.textContent("#usageText"));
  console.log("Zeilen Abo:", await page.$$eval("#tbody tr", r => r.length), "| belegt:", await page.$$eval("#tbody .b-ok", b => b.length));
  console.log("JS-Fehler:", errors.length ? errors : "keine");
  await browser.close();
})().catch(e => { console.error(e); process.exit(1); });
