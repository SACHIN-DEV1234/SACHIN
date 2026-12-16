// Talks to the Guardian native host over one persistent native messaging port.
const NATIVE_HOST = "com.guardian.host";
const CALL_TIMEOUT_MS = 5000;
const CACHE_TTL_MS = 5 * 60 * 1000;
const ALLOW_TTL_MS = 10 * 60 * 1000;
const KNOWN_KEY = "knownSites";
const MAX_KNOWN = 500;
const RPC_ALLOWED = new Set([
  "ping", "check", "settings.get", "settings.set", "events.list", "stats.get",
]);

const verdictCache = new Map();
const pending = new Map();
let port = null;
let nextId = 1;
let offlineShown = null;

function hostOf(url) {
  try { return new URL(url).hostname; } catch { return null; }
}

function pageKey(url) {
  const u = new URL(url);
  u.hash = "";
  return u.href;
}

async function setOffline(offline) {
  if (offline === offlineShown) return;
  offlineShown = offline;
  await chrome.action.setBadgeText({ text: offline ? "!" : "" });
  if (offline) await chrome.action.setBadgeBackgroundColor({ color: "#ff3b5c" });
  await chrome.action.setTitle({
    title: offline ? "Guardian: protection offline" : "Guardian: protection on",
  });
}

function failAll(reason) {
  for (const finish of pending.values()) finish({ ok: false, error: reason }, false);
  pending.clear();
}

function ensurePort() {
  if (port) return port;
  try {
    port = chrome.runtime.connectNative(NATIVE_HOST);
  } catch {
    port = null;
    return null;
  }
  port.onMessage.addListener((msg) => {
    const finish = pending.get(msg.id);
    if (finish) {
      pending.delete(msg.id);
      finish(msg, true);
    }
  });
  port.onDisconnect.addListener(() => {
    void chrome.runtime.lastError;
    port = null;
    failAll("disconnected");
    setOffline(true);
  });
  return port;
}

function call(type, payload = {}) {
  return new Promise((resolve) => {
    const p = ensurePort();
    if (!p) {
      setOffline(true);
      return resolve({ ok: false, error: "unavailable" });
    }
    const id = nextId++;
    const timer = setTimeout(() => {
      if (pending.delete(id)) {
        setOffline(true);
        resolve({ ok: false, error: "timeout" });
      }
    }, CALL_TIMEOUT_MS);
    pending.set(id, (msg, reachable) => {
      clearTimeout(timer);
      if (reachable) setOffline(false);
      resolve(msg);
    });
    try {
      p.postMessage({ ...payload, id, type });
    } catch {
      clearTimeout(timer);
      pending.delete(id);
      port = null;
      setOffline(true);
      resolve({ ok: false, error: "unavailable" });
    }
  });
}

async function isAllowed(url) {
  const key = "allow:" + pageKey(url);
  const data = await chrome.storage.session.get(key);
  return Boolean(data[key] && data[key] > Date.now());
}

async function checkUrl(url) {
  const host = hostOf(url);
  const cached = verdictCache.get(host);
  if (cached && cached.expires > Date.now()) return cached.verdict;
  const r = await call("check", { url });
  if (!r.ok) return { blocked: false, reason: r.error || "backend-error" };
  verdictCache.set(host, { verdict: r, expires: Date.now() + CACHE_TTL_MS });
  return r;
}

// ---- Password alert: stores only hostnames, never passwords ----

async function knownSites() {
  const { [KNOWN_KEY]: list = [] } = await chrome.storage.local.get(KNOWN_KEY);
  return list;
}

async function rememberSite(host) {
  const list = await knownSites();
  if (list.includes(host)) return;
  list.push(host);
  if (list.length > MAX_KNOWN) list.splice(0, list.length - MAX_KNOWN);
  await chrome.storage.local.set({ [KNOWN_KEY]: list });
}

chrome.webNavigation.onBeforeNavigate.addListener(async (details) => {
  if (details.frameId !== 0) return;
  if (!/^https?:/.test(details.url)) return;
  if (await isAllowed(details.url)) return;

  const verdict = await checkUrl(details.url);
  if (!verdict.blocked) return;

  if (verdict.reason === "blocklist") call("firewall.block", { url: details.url });

  const page = chrome.runtime.getURL("warning.html") + "?" + new URLSearchParams({
    url: details.url,
    domain: verdict.domain || hostOf(details.url),
    category: verdict.category || "unknown",
  });
  chrome.tabs.update(details.tabId, { url: page });
});

chrome.runtime.onMessage.addListener((msg, sender, sendResponse) => {
  if (sender.id !== chrome.runtime.id) return;

  // Content scripts on web pages: they have a tab and the page URL.
  if (msg.type === "password-focus" || msg.type === "password-submitted") {
    const host = sender.tab && sender.url && /^https?:/.test(sender.url) ? hostOf(sender.url) : null;
    if (!host) return;
    if (msg.type === "password-submitted") {
      rememberSite(host).then(() => sendResponse({ ok: true }));
    } else {
      knownSites().then((list) => sendResponse({ known: list.includes(host) }));
    }
    return true;
  }

  if (msg.type === "allow" && /^https?:/.test(msg.url)) {
    const key = "allow:" + pageKey(msg.url);
    Promise.all([
      chrome.storage.session.set({ [key]: Date.now() + ALLOW_TTL_MS }),
      call("firewall.unblock", { url: msg.url }),
    ]).then(() => sendResponse({ ok: true }));
    return true;
  }

  if (msg.type === "rpc" && RPC_ALLOWED.has(msg.name)) {
    call(msg.name, msg.payload || {}).then(sendResponse);
    return true;
  }
});
