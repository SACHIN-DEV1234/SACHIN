// Runs on web pages. Never reads, stores, or sends what the user types.
// It only asks the background page whether this site was used for a password before.
(() => {
  if (window.top !== window) return;               // main frame only
  if (!/^https?:$/.test(location.protocol)) return;

  let shown = false;

  function showBanner(host) {
    const holder = document.createElement("div");
    holder.style.cssText = "position:fixed;top:12px;right:12px;z-index:2147483647;";
    const root = holder.attachShadow({ mode: "closed" });

    // Static markup only. The host name is inserted with textContent.
    root.innerHTML = `
      <style>
        .box { font: 14px Arial, sans-serif; background: #0b0f14; color: #e5e7eb;
               border: 1px solid #00e0ff; border-radius: 10px; padding: 14px 16px;
               width: 300px; box-shadow: 0 6px 24px rgba(0,0,0,.5); }
        h2 { margin: 0 0 6px; font-size: 15px; color: #facc15; }
        p { margin: 0 0 10px; line-height: 1.4; }
        button { background: #00e0ff; color: #000; border: 0; border-radius: 6px;
                 padding: 6px 12px; font-weight: bold; cursor: pointer; }
      </style>`;
    const box = document.createElement("div");
    box.className = "box";
    const title = document.createElement("h2");
    title.textContent = "New site";
    const body = document.createElement("p");
    body.textContent =
      `You haven't signed in to ${host} before. Check the address bar before you type your password.`;
    const ok = document.createElement("button");
    ok.textContent = "Got it";
    ok.addEventListener("click", () => holder.remove());
    box.append(title, body, ok);
    root.append(box);
    document.documentElement.append(holder);
    setTimeout(() => holder.remove(), 20000);
  }

  document.addEventListener("focusin", async (e) => {
    const el = e.target;
    if (shown || !(el instanceof HTMLInputElement) || el.type !== "password") return;
    try {
      const r = await chrome.runtime.sendMessage({ type: "password-focus" });
      if (r && r.known === false) {
        shown = true;
        showBanner(location.hostname);
      }
    } catch {
      // Extension was reloaded or is unavailable: stay quiet rather than break the page.
    }
  }, true);

  document.addEventListener("submit", (e) => {
    const form = e.target;
    if (form && form.querySelector && form.querySelector('input[type="password"]')) {
      chrome.runtime.sendMessage({ type: "password-submitted" }).catch(() => {});
    }
  }, true);
})();
