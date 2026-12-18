const count = n => n == null ? "Unknown" : BigInt(n).toLocaleString("en-US");
const totals = box("totals");
const controls = box("row between");
const content = box("stack");
const notes = box("stack");
const selected = new Map([[data.current, data.focus], [data.baseline, 0]]);
const captures = data.baseline ? [data.baseline, data.current] : [data.current];

// These questions guide the next measurement. A charge alone cannot
// identify which application statement incurred it.
const prompts = new Map([
  ["Heap pages", "Which records touch these heap pages? Try a narrower read and check the same result and write costs."],
  ["Stable pages", "Which stable regions were touched? Compare page ranges for the same operation as stored data grows."],
  ["System API", "Which calls dominate the charge? Compare the recorded rules and invocation counts in this execution."],
  ["Stable API", "How many stable reads and writes ran, and how many bytes did they move? Include index maintenance."],
  ["Static Wasm", "Inspect hot blocks in the symbolized profile. Check repeated work in the loop before changing it."],
  ["Dynamic Wasm", "Inspect dynamic sites in the symbolized profile. Repeat with different payload sizes."],
  ["Other known", "Inspect the recorded charge rules before attributing this cost to application code."]
]);

function bars(entries, total, unit, onSelect) {
  const rows = box("bars");
  const max = total == null ? 0n : BigInt(total);
  for (const row of entries) {
    const value = row.instructions;
    let share = "";
    const meter = box("meter");
    if (max && value != null && BigInt(value) <= max) {
      const percent = Number(BigInt(value)*10000n / max)/100;
      share = " · " + (percent === 0 && BigInt(value) > 0n ? "<0.01" : percent.toFixed(1)) + "%";
      const fill = box("fill");
      fill.style.width = percent + "%";
      meter.append(fill);
    }
    const label = el("span","",row.name,el("small","",share));
    const line = onSelect ? button(label, () => {
      for (const other of rows.children) other.setAttribute("aria-pressed", other === line);
      onSelect(row);
    }, row === entries[0], "legend") : box("legend",label);
    line.append(el("span","num",count(value)));
    if (meter.childElementCount) line.append(meter);
    rows.append(line);
  }
  return box("panel stack",el("span","label",unit),rows);
}

function show(source, functions = false) {
  totals.replaceChildren();
  for (const [i, capture] of captures.entries()) {
    const title = data.baseline ? (i ? "Candidate" : "Baseline") : capture.label;
    const info = box("stack",box("row between",el("strong","",title),
      el("small","",count(capture.executions)+" execution"+(capture.executions==="1"?"":"s"))),
      box("row",box("stat",count(capture.instructions)),el("span","muted","retained instructions")));
    totals.append(data.baseline ? button(info,()=>show(capture),source===capture,"total") : info);
  }
  controls.replaceChildren();
  content.replaceChildren();
  notes.replaceChildren();
  if (data.baseline) notes.append(el("p","muted","Independent captures. Check the same workload, completed operations and coverage before comparing costs. Execution counts alone do not measure throughput."));
  for (const warning of source.warnings) notes.append(box("warn",warning));
  if (source.functions.length) controls.append(box("row",
    button("Executions",()=>show(source),!functions),
    button("Functions",()=>show(source,true),functions)));
  if (functions) {
    const basis = source.kind === "summary" ? "Entrypoints · reported instructions" : "Wasm functions · attributed instructions";
    content.append(bars(source.functions,source.instructions,basis),
      el("p","muted","Percentages use the retained total. Functions can omit costs and overlap the execution breakdown."));
    return;
  }
  const i = selected.get(source);
  const c = source.captures[i];
  const order = source.kind === "summary" ? "Cost rank" : "Execution";
  if (source.captures.length > 1) {
    const choose = picker(order, source.captures.map((entry,j) =>
      `${order} ${j+1} · ${entry.name} · ${count(entry.instructions)}`),i,
      j => { selected.set(source,j); show(source); });
    controls.append(choose);
  }
  const details = box("stack",box("row between",el("h2","",c.name),el("span","pill",c.outcome)));
  if (BigInt(source.executions) !== 1n)
    details.append(box("row",el("span","num",count(c.instructions)),el("small","","instructions in this execution")));
  const memory = el("dl","");
  for (const [name, value] of [["Heap accessed",c.accessed],["Heap dirty",c.dirty],
         ["Stable accessed",c.stableAccessed],["Stable dirty",c.stableDirty]]) {
    memory.append(el("dt","",name),el("dd","num",count(value)));
  }
  const pages = box("panel stack",el("span","label","Memory · pages"),memory,
    el("small","","Unknown means unmeasured or incomplete."));
  if (c.charges.length) {
    const sorted = c.charges.slice().sort((a,b)=>Number(BigInt(b.instructions)-BigInt(a.instructions)));
    const question = box("stack");
    question.setAttribute("aria-live","polite");
    function explain(row) {
      question.replaceChildren(el("strong","",row.name),el("p","",prompts.get(row.name)));
    }
    const ledger = bars(sorted, c.instructions,"Inspect a charge · instructions",explain);
    explain(sorted[0]);
    details.append(box("columns",ledger,box("stack",box("panel",question),pages)));
  } else {
    details.append(pages,el("p","muted","No reconciled charge breakdown in this export."));
  }
  content.append(details);
}

root.append(totals,controls,content,notes);
show(data.current);
