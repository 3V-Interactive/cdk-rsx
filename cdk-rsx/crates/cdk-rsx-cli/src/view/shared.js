const data = JSON.parse(document.getElementById("snapshot").textContent);
const root = document.getElementById("root");

// Treat labels and symbols from the export as text, including in tooltips.
function el(tag, cls, ...children) {
  const item = document.createElement(tag);
  item.className = cls;
  item.append(...children);
  return item;
}

function box(cls, ...children) {
  return el("div", cls, ...children);
}

function button(name, handler, active, cls = "") {
  const item = el("button", cls, name);
  if (active !== undefined) item.setAttribute("aria-pressed", active);
  item.onclick = handler;
  return item;
}

function picker(title, labels, selected, change) {
  const select = el("select", "");
  select.setAttribute("aria-label", title);
  labels.forEach(label => select.add(new Option(label)));
  select.selectedIndex = selected;
  select.onchange = () => change(select.selectedIndex);
  return select;
}

// A snapshot starts in dark mode even inside a light conversation.
// Keep changes local to this file, without storage or browser permissions.
function themeToggle() {
  const page = document.documentElement;
  function refresh() {
    const light = page.dataset.theme === "light";
    toggle.textContent = light ? "◐" : "☼";
    toggle.title = light ? "Use dark theme" : "Use light theme";
    toggle.setAttribute("aria-label",toggle.title);
  }
  const toggle = button("", () => {
    page.dataset.theme = page.dataset.theme === "light" ? "dark" : "light";
    refresh();
  }, undefined, "theme-toggle");
  refresh();
  return toggle;
}
