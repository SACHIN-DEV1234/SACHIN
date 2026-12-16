const enforce = document.getElementById("enforce");
const statusEl = document.getElementById("status");

function rpc(name, payload = {}) {
  return chrome.runtime.sendMessage({ type: "rpc", name, payload });
}

async function load() {
  const s = await rpc("settings.get");
  if (!s.ok) {
    statusEl.textContent = "Guardian's background service is not reachable. See the README.";
    enforce.disabled = true;
    return;
  }
  enforce.checked = s.enforcement;
  enforce.disabled = !s.firewall_available;
  if (s.disable_pending_since) {
    statusEl.textContent = "Firewall blocking turns off in about 15 minutes.";
  } else {
    statusEl.textContent = s.firewall_available ? "" : "Firewall helper not found.";
  }
}

enforce.addEventListener("change", async () => {
  const r = await rpc("settings.set", { enabled: enforce.checked });
  if (!r.ok) {
    statusEl.textContent = "Could not change the setting.";
    enforce.checked = !enforce.checked;
    return;
  }
  statusEl.textContent = enforce.checked
    ? "Firewall blocking is on."
    : "Firewall blocking turns off in about 15 minutes.";
});

document.getElementById("clear").addEventListener("click", async () => {
  await chrome.storage.local.remove("knownSites");
  statusEl.textContent = "Remembered sites cleared.";
});

load();
