const list = document.getElementById("list");

function text(tag, value, cls) {
  const el = document.createElement(tag);
  el.textContent = value;
  if (cls) el.className = cls;
  return el;
}

async function render() {
  const all = await chrome.management.getAll();
  const others = all.filter((e) => e.type === "extension" && e.id !== chrome.runtime.id);
  others.sort((a, b) => riskReasons(b).length - riskReasons(a).length);

  list.replaceChildren();
  if (!others.length) {
    list.append(text("p", "No other extensions are installed.", "note"));
    return;
  }
  for (const info of others) {
    const reasons = riskReasons(info);
    const card = document.createElement("div");
    card.className = "card";
    const name = text("div", info.name, "name");
    if (!info.enabled) name.append(text("span", "  (disabled)", "off"));
    card.append(name);
    card.append(text("div", `Installed: ${info.installType}. ID: ${info.id}`, "meta"));
    if (reasons.length) {
      for (const r of reasons) card.append(text("div", "• " + r, "reason"));
    } else {
      card.append(text("div", "No risky permissions found.", "clean"));
    }
    list.append(card);
  }
}

render();
