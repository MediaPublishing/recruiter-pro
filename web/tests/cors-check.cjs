// Prüft ohne Kosten, ob die AI-Anbieter direkt aus der lokal geöffneten HTML-Datei erreichbar sind.
// Ein absichtlich falscher Schlüssel muss "Schlüssel ungültig (401)" ergeben, nicht "Keine Verbindung".
// Aufruf: node cors-check.cjs <pfad-zu-playwright-core>
const path = require("path");
const { chromium } = require(process.argv[2]);
(async () => {
  const b = await chromium.launch({ channel: process.env.PW_CHANNEL || undefined });
  const p = await b.newPage();
  await p.goto("file://" + path.resolve(__dirname, "..", "Recruiter-Pro.html"));
  await p.click('[data-view="einstellungen"]');
  for (const prov of ["anthropic", "openai", "gemini", "openrouter"]) {
    await p.selectOption("#provider", prov);
    await p.fill("#apiKey", "ungueltiger-test-schluessel");
    await p.click("#testKey");
    await p.waitForFunction(() => !/Teste/.test(document.querySelector("#testResult").textContent), null, { timeout: 60000 });
    console.log(prov, "→", await p.textContent("#testResult"));
  }
  await b.close();
})();
