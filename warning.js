const params = new URLSearchParams(location.search);
const url = params.get("url") || "";
const category = params.get("category") || "";

// Plain text only: anything from the URL is inserted with textContent.
document.getElementById("domain").textContent = params.get("domain") || "";
document.getElementById("category").textContent = describe(category);

// Map each warning category to the help page that explains it.
const HELP_PAGES = {
  "brand-impersonation": "help/lookalike-domains.html",
  "typosquat": "help/lookalike-domains.html",
  "ip-address-url": "help/ip-address-links.html",
  "phishing-pattern": "help/phishing-basics.html",
};
document.getElementById("help").href = HELP_PAGES[category] || "help/index.html";

function describe(cat) {
  const labels = {
    "brand-impersonation": "the name imitates a known company",
    "typosquat": "the name looks like a misspelled known company",
    "ip-address-url": "the site uses a numeric address",
    "phishing-pattern": "the address uses common phishing wording",
    "blocklist": "the site is on Guardian's threat list",
  };
  return labels[cat] || cat || "unknown";
}

document.getElementById("back").addEventListener("click", () => history.back());

document.getElementById("continue").addEventListener("click", async () => {
  if (!/^https?:\/\//.test(url)) return;
  await chrome.runtime.sendMessage({ type: "allow", url });
  location.replace(url);
});
