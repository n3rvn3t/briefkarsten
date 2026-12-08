// Speichermessung: startet die App über tauri-driver, spielt Szenarien ab und misst PSS/RSS
// des App-Prozesses und aller WebKit-Kindprozesse. Aufruf über messen.sh.
import fs from "node:fs";
import { spawn } from "node:child_process";
const [,, app, mode, outFile] = process.argv;
const WD = "http://127.0.0.1:4444";
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
async function wd(method, path, body) {
  const r = await fetch(WD + path, { method, headers: { "content-type": "application/json" }, body: body ? JSON.stringify(body) : undefined });
  const j = await r.json();
  if (j.value && j.value.error) throw new Error(path + ": " + j.value.error + " " + j.value.message);
  return j.value;
}
let sid;
const js = (script, args = []) => wd("POST", `/session/${sid}/execute/sync`, { script, args });
const invoke = (cmd, a = {}) => wd("POST", `/session/${sid}/execute/async`, {
  script: `const done = arguments[arguments.length-1]; window.__TAURI_INTERNALS__.invoke(arguments[0], arguments[1]).then(v => done({ok: v}), e => done({err: String(e)}));`,
  args: [cmd, a] });

function tree() {
  const procs = {};
  for (const p of fs.readdirSync("/proc").filter((x) => /^\d+$/.test(x))) {
    try {
      const st = fs.readFileSync(`/proc/${p}/stat`, "utf8");
      const m = st.match(/^\d+ \((.*)\) \S (\d+)/);
      procs[p] = { name: m[1], ppid: m[2] };
    } catch {}
  }
  const root = Object.keys(procs).find((p) => procs[p].name.startsWith("briefkarsten") || procs[p].name === app.split("/").pop().slice(0, 15));
  const out = [];
  const isDesc = (p) => { let q = p; for (let i = 0; i < 20 && q; i++) { if (q === root) return true; q = procs[q]?.ppid; } return false; };
  for (const p of Object.keys(procs)) {
    if (!isDesc(p)) continue;
    try {
      const s = fs.readFileSync(`/proc/${p}/smaps_rollup`, "utf8");
      const kb = (k) => +(s.match(new RegExp("^" + k + ":\\s+(\\d+)", "m"))?.[1] ?? 0);
      out.push({ pid: p, name: procs[p].name, pss: Math.round(kb("Pss") / 1024), rss: Math.round(kb("Rss") / 1024), anon: Math.round(kb("Anonymous") / 1024) });
    } catch {}
  }
  return out;
}
const results = [];
function measure(label) {
  const t = tree();
  const total = t.reduce((a, b) => a + b.pss, 0);
  const rss = t.reduce((a, b) => a + b.rss, 0);
  results.push({ label, totalPss: total, totalRss: rss, procs: t });
  if (outFile) fs.writeFileSync(outFile, JSON.stringify(results, null, 1));
  console.log(`${label}: PSS ${total} MB, RSS ${rss} MB  ` + t.map((p) => `${p.name}=${p.pss}`).join(" "));
}
async function rows() { return js(`return document.querySelectorAll("button.row").length`); }
async function scrollAll(max) {
  // Bis ans Ende scrollen, bis die Liste nicht mehr wächst (mit und ohne virtuelle Liste).
  let last = -1, same = 0;
  for (let i = 0; i < 400 && same < 4; i++) {
    await js(`const l = document.querySelector("section.list"); l.scrollTop = l.scrollHeight; l.dispatchEvent(new Event("scroll"));`);
    await sleep(500);
    const h = await js(`return document.querySelector("section.list").scrollHeight`);
    same = h === last ? same + 1 : 0;
    last = h;
  }
  const last_ = await js(`const r = [...document.querySelectorAll("button.row")]; return r.at(-1)?.dataset.key.split("\u0000").pop() + " / DOM " + r.length`);
  return last_;
}
async function openMails(n) {
  for (let i = 0; i < n; i++) {
    await js(`const rows = [...document.querySelectorAll("button.row")]; const cur = rows.findIndex(r => r.classList.contains("selected")); const r = rows[cur < 0 ? 0 : Math.min(rows.length - 1, cur + 3)]; r.scrollIntoView({ block: "center" }); r.click();`);
    await sleep(600);
  }
}
async function clickFolder(name) {
  return js(`const b = [...document.querySelectorAll("nav.folders button")].find(b => b.textContent.trim().startsWith(arguments[0])); if (b) b.click(); return !!b;`, [name]);
}

const s = await wd("POST", "/session", { capabilities: { alwaysMatch: { "tauri:options": { application: app } } } });
sid = s.sessionId;
await sleep(4000);
try {
  if (mode === "setup") {
    const r = await invoke("add_account", { input: { display_name: "Test", email: "test@mail.test", username: "test@mail.test", password: "geheim",
      imap_host: "mail.test", imap_port: 993, imap_security: "tls", smtp_host: "mail.test", smtp_port: 465, smtp_security: "tls" } });
    console.log(JSON.stringify(r).slice(0, 200));
    const id = r.ok.id;
    for (let i = 0; i < 120; i++) {
      await sleep(5000);
      const f = await invoke("list_folders", { accountId: id });
      const counts = {};
      for (const fo of f.ok ?? []) { const m = await invoke("list_messages", { accountId: id, folder: fo.path, limit: 20000 }); counts[fo.path] = m.ok?.length; }
      console.log(JSON.stringify(counts));
      if (counts.INBOX >= 5000 && counts.Archiv >= 5000) break;
    }
    await sleep(60000); // Körper im Hintergrund laden lassen
  } else if (mode === "empty") {
    await sleep(15000); measure("0 ohne Konto");
  } else {
    await sleep(15000);
    console.log("Zeilen im DOM:", await rows(), await js(`return document.querySelector("section.list")?.innerText.slice(0, 200)`));
    measure("1 Start nach 15 s");
    await sleep(45000);
    measure("1b Start nach 60 s (Posteingang, 200 Mails)");
    await openMails(20);
    measure("2 20 Mails geöffnet");
    const n = await scrollAll(5000);
    measure(`3 Posteingang ganz gescrollt (${n} Zeilen)`);
    await sleep(5000);
    measure("4 nach 5 s Ruhe");
    await clickFolder("Archiv"); await sleep(3000);
    const n2 = await scrollAll(5000);
    measure(`5 Archiv ganz gescrollt (${n2} Zeilen)`);
    await clickFolder("Posteingang"); await sleep(5000);
    measure("6 zurück im Posteingang");
    await invoke("set_background", { enabled: true });
    await js(`setTimeout(() => window.__TAURI_INTERNALS__.invoke("plugin:window|close", { label: "main" }), 100)`).catch(() => {});
    await sleep(30000);
    measure("7 Fenster geschlossen (läuft im Infobereich)");
    // Zweiter Start holt das Fenster zurück (Single-Instance), die Oberfläche wird neu aufgebaut.
    spawn(app, [], { detached: true, stdio: "ignore" }).unref();
    await sleep(15000);
    measure("8 Fenster wieder geöffnet");
  }
} catch (e) { console.log("FEHLER", e); }
if (outFile) fs.writeFileSync(outFile, JSON.stringify(results, null, 1));
try { await wd("DELETE", `/session/${sid}`); } catch {}
