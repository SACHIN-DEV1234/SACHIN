const $ = (id) => document.getElementById(id);
let enforcement = false;

function rpc(name, payload = {}) {
  return chrome.runtime.sendMessage({ type: "rpc", name, payload });
}

function setBackend(text, cls) {
  const el = $("backend");
  el.textContent = text;
  el.className = "badge " + cls;
}

function renderFirewall(settings) {
  enforcement = settings.enforcement;
  const btn = $("toggle");
  $("fwState").textContent = enforcement ? "On" : "Off";
  if (!settings.firewall_available) {
    btn.textContent = "Helper not installed";
    btn.disabled = true;
    $("fwNote").textContent = "The firewall helper isn't running. Browser protection still works.";
    return;
  }
  btn.disabled = false;
  btn.textContent = enforcement ? "Turn off" : "Turn on";
}

function renderEvents(list) {
  const tbody = $("events");
  tbody.replaceChildren();
  $("noEvents").hidden = list.length > 0;
  for (const e of list) {
    const tr = document.createElement("tr");
    const action = e.count > 1 ? `${e.action} (x${e.count})` : e.action;
    [e.ts.slice(0, 19).replace("T", " "), e.domain, e.category || "-", action].forEach((text, i) => {
      const td = document.createElement("td");
      td.textContent = text; // textContent: domains are never parsed as HTML
      if (i === 1) td.className = "domain";
      tr.appendChild(td);
    });
    tbody.appendChild(tr);
  }
}

async function refresh() {
  const ping = await rpc("ping");
  if (!ping.ok) {
    setBackend("Offline", "bad");
    return;
  }
  const [stats, settings, events] = await Promise.all([
    rpc("stats.get"),
    rpc("settings.get"),
    rpc("events.list", { limit: 50 }),
  ]);
  setBackend("Connected", "on");
  $("entries").textContent = ping.entries;
  $("blocked24").textContent = stats.blocked_last_24h;
  renderFirewall(settings);
  renderEvents(events.events || []);
}

$("toggle").addEventListener("click", async () => {
  $("toggle").disabled = true;
  const r = await rpc("settings.set", { enabled: !enforcement });
  $("msg").textContent = r.ok
    ? (r.enforcement ? "Firewall blocking is on." : "Firewall blocking is off.")
    : "Could not change the setting.";
  await refresh();
});

refresh();
setInterval(refresh, 10000);
