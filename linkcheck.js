const input = document.getElementById("input");
const results = document.getElementById("results");

function line(text, cls) {
  const p = document.createElement("div");
  if (cls) p.className = cls;
  p.textContent = text;
  return p;
}

async function check(url) {
  return chrome.runtime.sendMessage({ type: "rpc", name: "check", payload: { url } });
}

document.getElementById("scan").addEventListener("click", async () => {
  const text = input.value;
  const urls = extractUrls(text);
  const hits = urgencyHits(text);
  results.replaceChildren();

  if (hits.length) {
    results.append(line("Pressure wording found: " + hits.join(", ") +
      ". Scammers use urgency to rush you. Confirm through the official app or by typing the address yourself.", "notice"));
  }
  if (!urls.length) {
    results.append(line("No links found in the text.", "note"));
    return;
  }

  for (const url of urls) {
    const row = document.createElement("div");
    row.className = "row";
    const host = document.createElement("div");
    host.className = "host";
    host.textContent = url;
    row.append(host);

    if (looksLikeIpHost(url)) {
      row.append(line("Uses a numeric address instead of a site name. Be cautious.", "warn"));
    }
    const r = await check(url);
    if (!r.ok) {
      row.append(line("Guardian's background service isn't reachable, so this link wasn't checked.", "warn"));
    } else if (r.blocked && r.reason === "blocklist") {
      row.append(line("Known bad site on the blocklist. Don't open it.", "bad"));
    } else if (r.blocked) {
      row.append(line("Suspicious: " + (r.detail || r.category) + ". Check before opening.", "warn"));
    } else {
      row.append(line("No known problem. This doesn't guarantee the site is safe.", "ok"));
    }
    results.append(row);
  }
});
