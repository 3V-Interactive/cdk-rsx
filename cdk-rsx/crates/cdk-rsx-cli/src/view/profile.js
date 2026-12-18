const count = n => n == null ? "Unknown" : BigInt(n).toLocaleString("en-US");
const maxOf = values => values.reduce((m, n) => n != null && BigInt(n) > m ? BigInt(n) : m, 0n);
const ratio = (value, total) => value != null && Number(total) > 0 ? Number(value) / Number(total) : 0;
const note = text => el("small", "", text);
const num = value => el("span", "num", count(value));
const heading = text => el("h2", "", text);
const panel = (...items) => box("prof-panel stack", ...items);
const stat = (title, value, caption) => box("prof-stat", note(title), el("strong", "", count(value)), note(caption));

function share(value, total) {
  if (value == null || !total || !BigInt(total) || BigInt(value) > BigInt(total)) return "—";
  const tenths = (BigInt(value) * 1000n + BigInt(total) / 2n) / BigInt(total);
  return !tenths && BigInt(value) ? "<0.1%" : (Number(tenths) / 10).toFixed(1) + "%";
}

const {current, baseline} = data;
const sources = baseline ? [baseline, current] : [current];
const selected = new Map([[current, data.focus], [baseline, 0]]);
const entry = source => source.captures[selected.get(source)];
const title = source => source === current ? "Candidate" : "Baseline";
const summary = current.kind === "summary";
const order = summary ? "Cost rank" : "Execution";
const tabs = ["Compute", "Executions", "Memory"];
if (sources.some(s => s.functions.length)) tabs.push("Functions");
if (baseline) tabs.push("Compare");
let source = current;
let tab = tabs.find(t => t.toLowerCase() === data.initialTab) || tabs[0];
let metric = "instructions";
const nav = box("prof-tabs");
const totals = box(baseline ? "prof-pair" : "prof-stats");
const content = box("stack");

const pages = [
  ["accessed", "Heap accessed", "green"], ["dirty", "Heap dirty", "amber"],
  ["stableAccessed", "Stable accessed", "tone"], ["stableDirty", "Stable dirty", "purple"]
];

// An instruction charge cannot identify the application statement that incurred it.
const charges = new Map([
  ["Heap pages", ["green", "Which records touch these heap pages? Try a narrower read and check the same result and write costs."]],
  ["Stable pages", ["tone", "Which stable regions were touched? Compare page ranges for the same operation as stored data grows."]],
  ["System API", ["rose", "Which calls dominate the charge? Compare the recorded rules and invocation counts in this execution."]],
  ["Stable API", ["cyan", "How many stable reads and writes ran, and how many bytes did they move? Include index maintenance."]],
  ["Static Wasm", ["purple", "Inspect hot blocks in the symbolized profile. Check repeated work in the loop before changing it."]],
  ["Dynamic Wasm", ["amber", "Inspect dynamic sites in the symbolized profile. Repeat with different payload sizes."]],
  ["Other known", ["dim", "Inspect the recorded charge rules before attributing this cost to application code."]]
]);

function tinted(node, color) {
  node.style.setProperty("--series", "var(--" + color + ")");
  return node;
}

function track(value, total, color) {
  const fill = box("prof-fill");
  fill.style.width = ratio(value, total) * 100 + "%";
  return tinted(box("prof-track", fill), color);
}

function changeTab(next) {
  tab = next;
  render();
}

function selectExecution(s, i, selector) {
  selected.set(s, i);
  render();
  if (selector) content.querySelector(selector)?.focus({preventScroll: true});
}

function choose(s) {
  const name = baseline ? title(s) + " " + order : order;
  const control = picker(name, s.captures.map((row, i) =>
    order + " " + (i + 1) + " · " + row.name + " · " + count(row.instructions)),
    selected.get(s), i => selectExecution(s, i, "." + title(s)));
  control.className = title(s);
  return control;
}

function outcome(row) {
  const color = row.outcome === "reply" ? "green" : row.outcome === "unknown" ? "dim" : "rose";
  return tinted(el("span", "prof-status", row.outcome), color);
}

function captureTotals() {
  const row = entry(source);
  if (!baseline) {
    totals.replaceChildren(stat("Retained instructions", source.instructions, source.label),
      stat("Retained executions", source.executions, count(source.captures.length) + " shown"));
    if (source.executions === "1" && row.charges.length) {
      const sum = suffix => row.charges.filter(c => c.name.endsWith(suffix))
        .reduce((n,c) => n + BigInt(c.instructions), 0n);
      totals.append(stat("Wasm instructions", sum("Wasm"), "Static + dynamic"),
        stat("Page charges", sum("pages"), "Heap + stable"));
    } else if (source.executions !== "1") {
      totals.append(stat("Selected cost", row.instructions, order + " " + (selected.get(source) + 1)),
        box("prof-stat", note("Share of total"), el("strong", "", share(row.instructions, source.instructions)), outcome(row)));
    }
    return;
  }
  for (const [i, s] of sources.entries()) {
    totals.children[i].setAttribute("aria-pressed", tab !== "Compare" && source === s);
  }
}

// Export order and cost rank are both ordinal. No elapsed time is implied.
function distribution() {
  const metrics = [["instructions", "Instructions", "tone"], ...pages];
  const rows = source.captures;
  const [, label, color] = metrics.find(([key]) => key === metric);
  const max = maxOf(rows.map(r => r[metric]));
  const bars = box("prof-plot");
  const readout = el("span", "prof-readout");
  const describe = i => "#" + (i + 1) + " · " + rows[i].name + " · " + count(rows[i][metric]);
  readout.textContent = describe(selected.get(source));
  bars.onpointerleave = () => readout.textContent = describe(selected.get(source));
  rows.forEach((row, i) => {
    const bar = button("", () => selectExecution(source, i, ".prof-plot [aria-pressed=true]"),
      i === selected.get(source), "prof-bar");
    bar.title = describe(i);
    bar.setAttribute("aria-label", label + " · " + bar.title);
    bar.tabIndex = i === selected.get(source) ? 0 : -1;
    bar.onpointerenter = () => readout.textContent = bar.title;
    bar.onkeydown = event => {
      const next = {ArrowRight:i+1, ArrowLeft:i-1, Home:0, End:rows.length-1}[event.key];
      if (next != null && rows[next]) {
        event.preventDefault();
        selectExecution(source, next, ".prof-plot [aria-pressed=true]");
      }
    };
    if (row[metric] == null) bar.append(box("prof-missing"));
    else {
      const fill = tinted(box("prof-column"), color);
      fill.style.height = ratio(row[metric], max) * 100 + "%";
      if (metric === "instructions") {
        for (const part of row.charges) {
          const block = tinted(box("prof-fill"), charges.get(part.name)[0]);
          block.style.flexGrow = ratio(part.instructions, row.instructions);
          fill.append(block);
        }
      }
      bar.append(fill);
    }
    bars.append(bar);
  });
  const control = picker("Chart metric", metrics.map(m => m[1]), metrics.findIndex(m => m[0] === metric), i => {
    metric = metrics[i][0];
    render();
    content.querySelector(".prof-metric").focus();
  });
  control.className = "prof-metric";
  const head = box("row between", heading((summary ? "Cost ranks " : "Executions ") + "1–" + rows.length), control);
  if (rows.every(r => r[metric] == null)) return panel(head, note(label + " is unavailable for all shown executions."));
  return panel(head, bars, box("row between", readout, note("Peak shown · " + count(max))));
}

function ledger(row) {
  const chart = box("prof-ring");
  const dial = box("prof-dial");
  const list = box("prof-ledger");
  const detail = box("prof-detail");
  detail.setAttribute("aria-live", "polite");
  const sorted = row.charges.slice().sort((a,b) => Number(BigInt(b.instructions) - BigInt(a.instructions)));
  const svg = document.createElementNS("http://www.w3.org/2000/svg", "svg");
  svg.setAttribute("viewBox", "-55 -55 110 110");
  svg.setAttribute("aria-hidden", "true");
  chart.append(svg, dial);

  function highlight(i) {
    const part = sorted[i];
    for (const [j, b] of Array.from(list.children).entries()) {
      b.setAttribute("aria-pressed", i === j);
      svg.children[j].classList.toggle("active", i === j);
    }
    tinted(dial, charges.get(part.name)[0]);
    dial.replaceChildren(el("strong", "", share(part.instructions, row.instructions)), note(part.name));
    detail.replaceChildren(el("strong", "", part.name + " · "), charges.get(part.name)[1]);
  }

  let start = 0;
  sorted.forEach(({name, instructions}, i) => {
    const [color] = charges.get(name);
    const line = button(el("span", "row", el("i", "prof-key"), name), () => highlight(i), false, "prof-charge");
    line.append(track(instructions, row.instructions, color), num(instructions), note(share(instructions, row.instructions)));
    list.append(tinted(line, color));

    const arc = document.createElementNS(svg.namespaceURI, "circle");
    const length = ratio(instructions, row.instructions) * 100;
    arc.setAttribute("r", "41");
    arc.setAttribute("pathLength", "100");
    arc.setAttribute("stroke-dasharray", Math.max(length * .94, length - .35) + " 100");
    arc.setAttribute("stroke-dashoffset", -start);
    arc.onclick = () => highlight(i);
    svg.append(tinted(arc, color));
    start += length;
  });
  highlight(0);
  return [box("prof-breakdown", chart, list), detail];
}

function pageCounts(row) {
  const max = maxOf(pages.map(([key]) => row[key]));
  return box("prof-counts", ...pages.map(([key, name, color]) =>
    box("prof-page", note(name), num(row[key]), row[key] == null ? box("prof-missing") : track(row[key], max, color))));
}

function selectedDetails() {
  const row = entry(source);
  const details = panel(box("row between", heading(row.name), outcome(row)));
  if (source.captures.length > 1) details.prepend(choose(source));
  if (tab === "Compute" && row.charges.length) {
    details.append(box("row between", note("Instruction charges"), num(row.instructions)), ...ledger(row));
  } else if (tab === "Compute") {
    details.append(note("No reconciled charge breakdown in this export."));
  }
  if (tab === "Memory" || pages.some(([key]) => row[key] != null)) {
    details.append(box("row between", note("Memory · pages"), note("Unknown means unmeasured or incomplete.")), pageCounts(row));
  } else details.append(note("Page counts are unknown for this execution."));
  if (tab === "Memory") {
    const fees = row.charges.filter(c => c.name.endsWith("pages"));
    const costs = panel(heading("Page charges"), note("Accessed and dirty counts can overlap. The ledger reports instruction charges separately."));
    for (const fee of fees) {
      costs.append(box("row between", fee.name, num(fee.instructions), note(share(fee.instructions, row.instructions) + " of execution")),
        track(fee.instructions, row.instructions, charges.get(fee.name)[0]));
    }
    if (!fees.length) costs.append(note(row.charges.length ? "No page charges recorded." : "No reconciled charge breakdown in this export."));
    content.append(details, costs);
  } else content.append(details);
}

// Never join symbol indexes between builds. Function costs belong to the capture.
function ranking(functions) {
  const entries = functions ? source.functions : source.captures;
  const title = functions ? (summary ? "Entrypoint costs" : "Wasm hotspots") : "Execution costs";
  if (!entries.length) return panel(heading(title), note("No functions in this capture."));
  const search = el("input", "prof-search");
  search.type = "search";
  search.placeholder = functions ? "Filter functions" : "Filter executions";
  search.setAttribute("aria-label", search.placeholder);
  const description = functions
    ? (summary ? "Reported instructions by entrypoint." : "Attributed instructions overlap the charge ledger and can omit costs.")
    : "Select an execution to inspect its charges.";
  const list = box("bars prof-list");
  const detail = box("prof-detail");
  detail.setAttribute("aria-live", "polite");
  const max = maxOf(entries.map(e => e.instructions));
  function filter() {
    list.replaceChildren();
    detail.replaceChildren();
    const query = search.value.toLowerCase();
    const sorted = entries.map((row,i) => ({...row,i})).filter(row => row.name.toLowerCase().includes(query))
      .sort((a,b) => Number(BigInt(b.instructions ?? -1) - BigInt(a.instructions ?? -1)));
    for (const row of sorted) {
      const name = functions ? row.name : "#" + (row.i + 1) + " " + row.name;
      // Keep the Wasm index and the method suffix in view on narrow screens.
      const index = name.match(/^#\d+ /)?.[0] || "";
      const label = el("span", "prof-symbol", index, el("span", "", el("bdi", "", name.slice(index.length))));
      const line = button(label, () => {
        if (!functions) {
          selected.set(source, row.i);
          changeTab("Compute");
          nav.firstChild.focus();
          return;
        }
        for (const other of list.children) other.setAttribute("aria-pressed", other === line);
        detail.replaceChildren(el("strong", "", row.name), box("row between",
          num(row.instructions), note(share(row.instructions, source.instructions) + " of retained instructions")));
      }, !functions && row.i === selected.get(source), "legend prof-rank");
      line.title = name;
      line.append(track(row.instructions, max, functions ? "purple" : "tone"), num(row.instructions),
        functions ? note(share(row.instructions, source.instructions)) : outcome(row));
      list.append(line);
    }
    if (!sorted.length) list.append(note("No matches."));
    else if (functions) list.firstChild.click();
    list.scrollTop = 0;
  }
  search.oninput = filter;
  filter();
  return panel(box("row between", heading(title), search), note(description), detail, list);
}

function comparison() {
  const options = box("prof-pair");
  for (const s of sources) {
    const row = entry(s);
    options.append(panel(box("row between", el("strong", "", title(s)), outcome(row)),
      ...(s.captures.length > 1 ? [choose(s)] : []), row.name));
  }
  const [a, b] = sources.map(entry);
  const grid = panel(box("prof-compare", heading("Selected costs"),
    tinted(el("small", "prof-label", "Baseline"), "purple"), tinted(el("small", "prof-label", "Candidate"), "green")));
  function pair(label, x, y, max) {
    const dual = box("prof-dual");
    for (const [i, n] of [x,y].entries()) dual.append(n == null ? box("prof-missing") : track(n, max, i ? "green" : "purple"));
    grid.append(box("prof-compare", box("prof-caption", label, dual), num(x), num(y)));
  }
  const max = maxOf([a.instructions, b.instructions]);
  pair("Instructions", a.instructions, b.instructions, max);
  for (const name of charges.keys()) {
    const values = [a,b].map(row => row.charges.length ? (row.charges.find(c => c.name === name)?.instructions ?? "0") : null);
    if (values.some(v => v != null && v !== "0")) pair(name, ...values, max);
  }
  const readings = pages.flatMap(([key]) => [a[key], b[key]]);
  if (readings.every(n => n == null)) grid.append(note("Page counts are unknown for both executions."));
  else {
    grid.append(note("Memory · pages"));
    const maxPages = maxOf(readings);
    for (const [key, name] of pages) pair(name, a[key], b[key], maxPages);
  }
  content.append(options, grid);
}

function render() {
  for (const [i, label] of tabs.entries()) nav.children[i].setAttribute("aria-pressed", label === tab);
  captureTotals();
  content.replaceChildren();
  if (tab === "Compare") return comparison();
  if (tab === "Functions" || tab === "Executions") content.append(ranking(tab === "Functions"));
  else {
    if (source.captures.length > 1) content.append(distribution());
    selectedDetails();
  }
}

for (const label of tabs) nav.append(button(label, () => {
  if (label === "Memory" && metric === "instructions") metric = "accessed";
  if (label === "Compute") metric = "instructions";
  changeTab(label);
}, false));
if (tab === "Memory") metric = "accessed";
const notes = box("prof-panel stack");
if (baseline) notes.append(note("Independent captures. Check the same workload, completed operations and coverage before comparing costs. Execution counts alone do not measure throughput."));
for (const s of sources) {
  if (baseline) totals.append(button(stat(title(s) + " · retained instructions", s.instructions, count(s.executions) +
    " execution" + (s.executions === "1" ? "" : "s")), () => {
    source = s;
    if (tab === "Compare") tab = "Compute";
    render();
  }, source === s, "total"));
  for (const warning of s.warnings) {
    const shared = baseline && current.warnings.includes(warning) && baseline.warnings.includes(warning);
    if (shared && s === current) continue;
    const prefix = shared ? "Both captures · " : baseline ? title(s) + " · " : "";
    notes.append(box("warn", prefix + warning));
  }
}
root.append(box("prof-nav", nav, themeToggle()), totals, content, notes);
render();
