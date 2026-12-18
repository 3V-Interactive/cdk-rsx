const flows = data.workflows;
const flow = id => flows.find(f => f.id === id);
const focus = data.focus || data.checkpoints[0] || {};
const graph = box("graph");
const inspector = box("panel stack inspector");
const heading = box("row between");
const trace = box("trace");
const links = box("stack");
const meanings = {
  Parallel: "Branches run independently. The next step waits for the join.",
  Remote: "The peer can commit before the caller learns the result.",
  Choice: "The first matching selector determines the route.",
  AwaitEvent: "This run waits for a matching event.",
  ScheduleWorkflow: "Scheduling work does not establish that it finished.",
  Wait: "The run can resume once its wait is satisfied."
};

function svg(tag, attrs) {
  const shape = document.createElementNS("http://www.w3.org/2000/svg", tag);
  for (const [key, val] of Object.entries(attrs)) shape.setAttribute(key, val);
  return shape;
}

// Show the join's continuation below its successful branches. All structural
// returns (including failures) remain individually inspectable in the panel.
function layout(f) {
  const byName = new Map(f.nodes.map(n => [n.name, n]));
  const outgoing = new Map();
  for (const n of f.nodes) {
    const edges = [];
    for (const e of n.edges) {
      if (n.kind === "Parallel" && e.kind === "Next") continue;
      if (e.kind !== "Join") edges.push(e);
      else if (e.label === "Join") {
        const after = byName.get(e.target).edges.find(a => a.kind === "Next");
        if (after) edges.push({...after, label:"After join", kind:"Join"});
      }
    }
    outgoing.set(n.name, edges);
  }
  // Reverse postorder keeps cycles visible without unrolling loops.
  const seen = new Set(), ordered = [];
  function visit(name) {
    if (seen.has(name)) return;
    seen.add(name);
    outgoing.get(name).forEach(e => visit(e.target));
    ordered.push(name);
  }
  for (const n of f.nodes) visit(n.name);
  const ranks = new Map();
  for (const name of ordered.reverse()) {
    const depth = ranks.get(name) || 0;
    ranks.set(name, depth);
    for (const e of outgoing.get(name)) {
      if (ordered.indexOf(e.target) > ordered.indexOf(name))
        ranks.set(e.target, Math.max(ranks.get(e.target) || 0, depth + 1));
    }
  }
  const levels = [];
  for (const n of f.nodes) (levels[ranks.get(n.name)] ??= []).push(n);
  const width = Math.max(...levels.map(row => row.length)) * 158 + 30;
  const height = levels.length * 86 + 3;
  const pos = new Map();
  levels.forEach((row, i) => row.forEach((n, k) =>
    pos.set(n.name, {x: width/2 + (k-(row.length-1)/2)*158, y: i*86+16})));
  return {width, height, pos, outgoing};
}

function draw(f, selected) {
  const {width, height, pos, outgoing} = layout(f);
  const lines = svg("svg", {width, height, "aria-hidden":"true"});
  const canvas = box("canvas", lines);
  canvas.style.width = width + "px";
  for (const [name, edges] of outgoing) {
    const from = pos.get(name);
    for (const e of edges) {
      const to = pos.get(e.target);
      const highlighted = selected === name || selected === e.target;
      const color = highlighted ? "var(--tone)" : "var(--dim)";
      const left = to.x < width/2;
      const bend = left ? 8 : width - 8;
      const mid = (from.y + 57 + to.y)/2;
      const path = to.y === from.y + 86
        ? `M${from.x} ${from.y+57} C${from.x} ${mid+8} ${to.x} ${mid-8} ${to.x} ${to.y}`
        : `M${from.x} ${from.y+57} v10 H${bend} V${to.y-10} H${to.x} V${to.y}`;
      const line = svg("path", {d:path, fill:"none", stroke:color, "stroke-width":highlighted?2:1.3,
        "stroke-dasharray":["Catch","Recovery","Join"].includes(e.kind)?"4 3":"none"});
      const tip = svg("title", {});
      tip.textContent = name + " → " + e.target + " · " + e.label;
      line.append(tip);
      lines.append(line, svg("path", {d:`M${to.x-4} ${to.y-6} h8 l-4 6 Z`, fill:color}));
    }
  }
  for (const n of f.nodes) {
    const p = pos.get(n.name);
    const item = button(el("strong","",n.label), () => show(f, n.name, true), n.name === selected, "node");
    const observed = data.checkpoints.filter(c => c.workflow === f.id && c.name === n.name);
    item.append(el("small","", n.kind, observed.length ? " · observed" : ""));
    item.title = n.name + " · " + n.kind;
    item.style.left = p.x - 72 + "px";
    item.style.top = p.y + "px";
    canvas.append(item);
  }
  graph.replaceChildren(canvas);
  const chosen = pos.get(selected);
  graph.scrollLeft = chosen.x - graph.clientWidth / 2;
  graph.scrollTop = chosen.y - graph.clientHeight / 2 + 28;
}

function show(f, name = f.start, moveFocus = false, sample) {
  const n = f.nodes.find(v => v.name === name);
  heading.replaceChildren(
    box("row", el("span","label","Takt"), el("strong","",f.id), el("span","pill","v"+f.version)),
    picker("Inspect state", f.nodes.map(node => node.name), f.nodes.indexOf(n), i => show(f,f.nodes[i].name))
  );
  if (flows.length > 1) {
    heading.prepend(picker("Select workflow", flows.map(v=>v.id), flows.indexOf(f), i=>show(flows[i])));
  }
  trace.replaceChildren(el("span","label","Installed checkpoints"));
  data.checkpoints.forEach(c => trace.append(button(c.step, () => show(flow(c.workflow), c.name, false, c), c === sample)));
  inspector.replaceChildren(
    box("row between", el("h2","",n.name), el("span","pill",n.kind))
  );
  if (sample) inspector.append(el("strong","",sample.step+" · model step "+sample.modelStep));
  if (meanings[n.kind]) inspector.append(el("p","",meanings[n.kind]));
  if (n.edges.length) {
    inspector.append(el("span","label","Connections"));
    for (const e of n.edges) {
      const link = button(el("span","",e.label), () => show(f,e.target,true), undefined, "link");
      link.append(el("strong","", "→ "+e.target));
      inspector.append(link);
    }
  }
  const fields = el("dl","");
  for (const [key, value] of n.details) fields.append(el("dt","",key), el("dd","",value));
  if (fields.childElementCount) inspector.append(fields);
  inspector.scrollTop = 0;
  links.replaceChildren(el("span","label","App-described handoffs · select a source or destination"));
  for (const l of data.links) {
    links.append(box("row",button(l.workflow+" / "+l.name,()=>show(flow(l.workflow),l.name),l.workflow===f.id && l.name===name),
      "→",button(l.to,()=>show(flow(l.to)),l.to===f.id)));
  }
  draw(f,name);
  if (moveFocus) graph.querySelector('[aria-pressed=true]').focus({preventScroll:true});
}

root.append(heading);
if (data.links.length) root.append(links);
if (data.checkpoints.length) root.append(trace);
root.append(box("columns", graph, inspector), el("p","muted",
  "Select a step to inspect its routes. Dashed lines mark catches, recovery or a join. " +
  (data.checkpoints.length ? "Only named checkpoints were matched to observations." :
    "This is the declared design. No execution is shown.")));
const first = flow(focus.workflow) || flows[0];
show(first,focus.name,false,data.focus ? undefined : data.checkpoints[0]);
