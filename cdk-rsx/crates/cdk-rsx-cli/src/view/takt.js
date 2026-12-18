// Snapshots contain declarations, and optionally named observations or a recording.
// Only the recording has elapsed time, cost and evidence that an edge was taken.
const flows = data.workflows;
const flow = id => flows.find(f => f.id === id);
const focus = data.focus || data.checkpoints[0] || {};
const run = data.recording;
let workflow = flow(focus.workflow) || flows[0];
let selected = focus.name || run?.visits.find(v=>v.status === "Blocked")?.name ||
  run?.current[0]?.name || workflow.start;
let tab = data.initialTab || "graph";
let sample, visit, eventRow;
let zoom = 1, fit = false, nearby = false;
const header = box("row between tk-head");
const tabs = el("nav","row tk-tabs");
tabs.setAttribute("aria-label","Workflow views");
const content = box("tk-content");
const inspector = el("section","tk-inspector");
const handoffs = box("tk-links");
root.append(header, tabs, content, inspector, handoffs);

const node = name => workflow.nodes.find(n => n.name === name);
const visits = name => run ? run.visits.filter(v => v.name === name) : [];
const observations = name => data.checkpoints.filter(c => c.workflow === workflow.id && c.name === name);
const exceptional = e => ["Catch", "Recovery"].includes(e.kind);
const words = s => String(s).replace(/([a-z])([A-Z])/g, "$1 $2");
const count = (n, what) => n + " " + what + (n === 1 ? "" : "s");
const kindColor = kind => ({
  Remote:"purple", Choice:"amber", Parallel:"tone", AwaitEvent:"purple", ScheduleWorkflow:"purple",
  Fail:"rose", Succeed:"green", Wait:"amber", Read:"green"
})[kind] || "tone";
const statusColor = status => /Completed|Succeeded|ConfirmedSuccess/.test(status) ? "green" :
  /Blocked|Failed|Reject|Failure/.test(status) ? "rose" :
  /Wait|Pending|Retry|Unknown/.test(status) ? "amber" : status ? "tone" : "dim";

function tint(element, color) {
  element.style.setProperty("--accent", "var(--" + color + ")");
  return element;
}

function statusBadge(status) {
  return tint(el("span","tk-badge", words(status)),statusColor(status));
}

function fields(entries) {
  const list = el("dl","");
  for (const [k,v] of entries) if (v != null) list.append(el("dt","",k), el("dd","",v));
  return list;
}

function glyph(path, size = 16) {
  const icon = svg("svg", {width:size,height:size,viewBox:"0 0 24 24", fill:"none", stroke:"currentColor",
    "stroke-linecap":"round","stroke-linejoin":"round","stroke-width":1.8,"aria-hidden":true});
  icon.append(svg("path",{d:path}));
  return icon;
}

function svg(tag, attrs) {
  const shape = document.createElementNS("http://www.w3.org/2000/svg", tag);
  for (const [key, val] of Object.entries(attrs)) shape.setAttribute(key, val);
  return shape;
}

function tool(label, path, action, active) {
  const b = button(glyph(path),action,active,"tk-tool");
  b.title = label;
  b.setAttribute("aria-label",label);
  return b;
}

function kindLabel(n) {
  const paths = {
    Remote:"M3 8h17l-5-5M21 16H4l5 5", Choice:"M12 2l10 10-10 10L2 12Z",
    Succeed:"M4 13l5 5L20 6", Fail:"M5 5l14 14M19 5L5 19",
    Parallel:"M2 12h5q3 0 3-3V8q0-3 3-3h8m-14 7q3 0 3 3v1q0 3 3 3h8",
    Wait:"M12 3a9 9 0 1 1-0.01 0M12 7v5l3 2",
    Read:"M4 4h16v16H4zM8 9h8m-8 5h5"
  };
  return tint(el("span","tk-kind",glyph(paths[n.kind] || "M9 5l-7 7 7 7M15 5l7 7-7 7",14),words(n.kind)),kindColor(n.kind));
}

// Longest forward paths align a fork's children and reserve a column for its
// continuation. Fold successful branch returns onto that continuation. Preserve
// the declared returns (including potential failures) in the inspector.
function layout(vertical) {
  const edges = new Map(), order = [];
  function visitNode(n) {
    if (edges.has(n.name)) return;
    const out = [];
    edges.set(n.name,out);
    for (const e of n.edges) {
      if (n.kind === "Parallel" && e.kind === "Next") continue;
      if (e.kind !== "Join") out.push(e);
      else if (e.returnKind === "success") {
        const after = node(e.target).edges.find(a => a.kind === "Next");
        if (after) out.push({...e, target:after.target, selected:e.selected && after.selected});
      }
    }
    out.sort((a,b)=>Number(exceptional(a))-Number(exceptional(b)));
    for (const e of out) visitNode(node(e.target));
    order.push(n);
  }
  workflow.nodes.forEach(visitNode);
  const index = new Map(order.reverse().map((n,i)=>[n.name,i]));
  const rank = new Map(), levels = [];
  for (const n of order) {
    const i = rank.get(n.name) || 0;
    (levels[i] ??= []).push(n);
    for (const e of edges.get(n.name)) {
      if (index.get(e.target) > index.get(n.name))
        rank.set(e.target, Math.max(i + 1,rank.get(e.target) || 0));
    }
  }
  // DFS discovery order keeps normal routes above recovery and branch 1 above 2.
  const positions = new Map();
  const lanes = Math.max(...levels.map(l=>l.length));
  const w = vertical ? 144 : 162, h = vertical ? 86 : 92;
  const length = vertical ? h : w, breadth = vertical ? w : h;
  const stride = length + (vertical ? 44 : 78);
  const cross = breadth + (vertical ? 20 : 42);
  const size = vertical ? (u,v)=>[v,u] : (u,v)=>[u,v];
  const [width,height] = size((levels.length-1)*stride+length+52,(lanes-1)*cross+breadth+(vertical?48:68));
  levels.forEach((level,i)=>{
    level.sort((a,b)=>index.get(b.name)-index.get(a.name));
    level.forEach((n,j)=>{
      const u = 26 + stride*i + length/2;
      const split = n.kind === "Parallel" || n.kind === "Choice";
      const v = (vertical ? 24 : 34) + breadth/2 + cross*(j + (split && level.length === 1 ? (lanes-1)/2 : 0));
      positions.set(n.name,{u,v,i});
    });
  });
  return {width,height,w,h,length,size,positions,edges};
}

function drawGraph() {
  const vertical = root.clientWidth < 540;
  const {width,height,w,h,length,size,positions,edges} = layout(vertical);
  const frame = box("tk-frame");
  const art = svg("svg",{width,height,"aria-hidden":true});
  const canvas = box("tk-canvas",art);
  const surface = box("tk-surface",canvas);
  const viewport = box("tk-viewport",surface);
  viewport.setAttribute("role","group");
  viewport.setAttribute("aria-label","Workflow graph. Choose a step with the arrow keys.");
  const tools = box("row tk-tools");
  const factor = button("",()=>scale(1),undefined,"tk-factor");
  factor.title = "Reset zoom";
  const focusButton = tool("Highlight connections","M9 4H4v5m11-5h5v5M4 15v5h5m6 0h5v-5M9 9h6v6H9z",()=>{
    nearby = !nearby;
    focusButton.setAttribute("aria-pressed",nearby);
    canvas.classList.toggle("tk-nearby",nearby);
    center();
  },nearby);
  tools.append(focusButton,tool("Zoom out","M5 12h14",()=>scale(zoom/1.2)),factor,
    tool("Zoom in","M5 12h14M12 5v14",()=>scale(zoom*1.2)),
    tool("Fit graph","M3 9V3h6m6 0h6v6M3 15v6h6m6 0h6v-6M3 3l6 6M21 3l-6 6M3 21l6-6m12 6-6-6",()=>scale(1,true)));
  const key = box("row tk-key");
  const legend = (name,color,dashed=false)=>key.append(tint(el("span",dashed?"dash":"",name),color));
  legend(run ? "Recorded" : "Selected",run ? "green":"tone");
  const all = workflow.nodes.flatMap(n=>n.edges);
  if (all.some(exceptional)) legend("Catch","amber",true);
  if (all.some(e=>e.kind==="Join")) legend("Join","purple",true);
  if (data.checkpoints.some(c=>c.workflow===workflow.id)) legend("Matched","green");
  const bar = box("row between tk-bar",key,tools);
  frame.append(viewport,bar);
  content.replaceChildren(frame);
  viewport.style.height = Math.min(vertical?368:330,height)+"px";
  Object.assign(canvas.style,{width:width+"px",height:height+"px"});
  canvas.classList.toggle("tk-nearby",nearby);
  const close = new Set([selected]);
  const xy = (a,b)=>size(a,b).join(" ");
  let lane = 0;
  for (const [from,out] of edges) {
    const a = positions.get(from);
    for (const e of out) {
      const b = positions.get(e.target);
      const near = from === selected || e.target === selected;
      if (near) { close.add(from); close.add(e.target); }
      const color = e.selected ? "green" : exceptional(e) ? "amber" :
        e.kind === "Join" ? "purple" : near && !run ? "tone" : "dim";
      const u = a.u + length/2, v = b.u - length/2;
      const mid = (u+v)/2;
      let d = "M"+xy(u,a.v);
      const bypass = b.i !== a.i + 1;
      if (bypass) {
        const depth = vertical ? width : height;
        const margin = 6 + (lane++ % 4)*(vertical ? 4 : 6);
        const rail = b.v > depth/2 ? depth-margin : margin;
        const turn = Math.sign(rail-a.v), back = Math.sign(rail-b.v), dir = Math.sign(v-u);
        d += " L"+xy(u+8,a.v)+" q"+xy(8,0)+" "+xy(8,turn*8)+" L"+xy(u+16,rail-turn*8)+
          " q"+xy(0,turn*8)+" "+xy(dir*8,turn*8)+" L"+xy(v-16-dir*8,rail)+
          " q"+xy(dir*8,0)+" "+xy(dir*8,-back*8)+" L"+xy(v-16,b.v+back*8)+
          " q"+xy(0,-back*8)+" "+xy(8,-back*8)+" L"+xy(v,b.v);
      } else {
        d += " C"+xy(mid,a.v)+" "+xy(mid,b.v)+" "+xy(v,b.v);
      }
      const group = svg("g",{class:near?"tk-close":""});
      tint(group,color);
      const tip = svg("title",{});
      tip.textContent = node(from).label+" → "+node(e.target).label+" · "+e.label;
      group.append(tip,svg("path",{d,fill:"none",stroke:"var(--accent)","stroke-width":near || e.selected ? 2 : 1.4,
        "stroke-dasharray":exceptional(e) || e.kind==="Join" ? "5 4":"none","stroke-linejoin":"round"}),
        svg("path",{d:"M"+xy(v,b.v)+" L"+xy(v-8,b.v-4)+" L"+xy(v-8,b.v+4)+"Z",fill:"var(--accent)"}));
      if (!bypass && out.find(x=>x.target===e.target) === e) {
        const label = svg("text",{x:size(mid,(a.v+b.v)/2)[0]+(vertical?8:0),y:size(mid,(a.v+b.v)/2)[1]-(vertical?0:8),
          "text-anchor":vertical?"start":"middle"});
        const text = exceptional(e) || e.label.includes(".") ? e.kind : e.label;
        label.textContent = text.length > 11 ? text.slice(0,10)+"…" : text;
        group.append(label);
      }
      art.append(group);
    }
  }
  let chosen;
  for (const n of workflow.nodes) {
    const p = positions.get(n.name);
    const [x,y] = size(p.u,p.v);
    const found = visits(n.name), last = current(n.name) || found.at(-1), hits = observations(n.name);
    const state = run ? last?.status || (incomplete() ? "No visit shown" : "Unvisited") : hits.length ? "Matched" : null;
    const item = button(kindLabel(n),()=>{
      if (fit) { fit = false; zoom = 1; }
      selectState(n.name,null,true);
    },selected===n.name,"tk-node");
    if (close.has(n.name)) item.classList.add("tk-close");
    if (selected === n.name) chosen = item;
    item.title = n.label+" · "+n.name+" · "+n.kind;
    item.append(el("strong","",title(n)));
    const footer = el("small","",state || (n.name === workflow.start ? "Start" : count(n.edges.length,"route")));
    if (state) {
      const color = hits.length ? "green" : statusColor(last?.status);
      tint(footer,color).classList.add("tk-state");
      if (found.length) footer.append(" · ", last.attemptCount > 1 ? count(last.attemptCount,"attempt") :
        found.length === 1 && last.finishedAt != null ? duration(last) : count(found.length,"visit"));
    }
    item.append(footer);
    Object.assign(item.style,{width:w+"px",height:h+"px",left:x-w/2+"px",top:y-h/2+"px"});
    canvas.append(item);
  }
  viewport.onkeydown = e=>{
    const directions = {ArrowLeft:[-1,0],ArrowRight:[1,0],ArrowUp:[0,-1],ArrowDown:[0,1]};
    if (!Object.hasOwn(directions,e.key) || e.altKey || e.ctrlKey || e.metaKey) return;
    e.preventDefault();
    const [dx,dy] = directions[e.key];
    const p = positions.get(selected);
    let distance = Infinity, next;
    for (const [name,q] of positions) {
      const [x,y] = size(q.u-p.u,q.v-p.v);
      if (x*dx+y*dy <= 0) continue;
      const score = Math.hypot(x,y) + Math.abs(x*dy-y*dx);
      if (score < distance) { distance = score; next = name; }
    }
    if (next) selectState(next,null,true);
  };
  function center() {
    const p = positions.get(selected);
    const [x,y] = size(p.u,p.v);
    viewport.scrollLeft = x*zoom - viewport.clientWidth/2;
    viewport.scrollTop = y*zoom - viewport.clientHeight/2;
    viewport.onscroll?.();
  }
  function scale(value, fitAll=false) {
    fit = fitAll;
    zoom = fit ? Math.min(1,viewport.clientWidth/width,viewport.clientHeight/height) : Math.min(2,Math.max(.15,value));
    factor.textContent = Math.round(zoom*100)+"%";
    Object.assign(surface.style,{width:width*zoom+"px",height:height*zoom+"px"});
    canvas.style.transform = "scale("+zoom+")";
    center();
  }
  if (!vertical && width > viewport.clientWidth) {
    // Let a pointer jump across a long graph. Keyboard users can jump to a
    // named step in the same graph with the state picker.
    const overview = svg("svg",{viewBox:"0 0 "+width+" "+height,class:"tk-overview",
      preserveAspectRatio:"none","aria-hidden":true});
    for (const [name,p] of positions) {
      const state = current(name) || visits(name).at(-1);
      const color = selected===name ? "tone" : statusColor(state?.status);
      overview.append(svg("rect",{x:p.u-w/2,y:p.v-h/2,width:w,height:h,rx:14,
        fill:"var(--"+color+")",opacity:state || selected===name ? 1 : .45}));
    }
    const windowBox = svg("rect",{fill:"var(--tone)","fill-opacity":.1,stroke:"var(--tone)",
      "stroke-width":1,"vector-effect":"non-scaling-stroke"});
    overview.append(windowBox);
    bar.insertBefore(overview,tools);
    viewport.onscroll = ()=>{
      windowBox.setAttribute("x",viewport.scrollLeft/zoom);
      windowBox.setAttribute("y",viewport.scrollTop/zoom);
      windowBox.setAttribute("width",Math.min(width,viewport.clientWidth/zoom));
      windowBox.setAttribute("height",Math.min(height,viewport.clientHeight/zoom));
      viewport.style.setProperty("--fade-left",viewport.scrollLeft>0?"36px":"0px");
      viewport.style.setProperty("--fade-right",viewport.scrollLeft+viewport.clientWidth<viewport.scrollWidth?"36px":"0px");
    };
    overview.onclick = e=>{
      const rect = overview.getBoundingClientRect();
      const x = width*(e.clientX-rect.left)/rect.width, y = height*(e.clientY-rect.top)/rect.height;
      const distance = p=>Math.hypot((p.u-x)/w,(p.v-y)/h);
      selectState([...positions].sort((a,b)=>distance(a[1])-distance(b[1]))[0][0]);
    };
  }
  scale(zoom,fit);
  let drag;
  viewport.onpointerdown = e=>{
    if (e.pointerType === "mouse" && e.button === 0 && !e.target.closest("button")) {
      drag = [e.clientX+viewport.scrollLeft,e.clientY+viewport.scrollTop];
      viewport.setPointerCapture(e.pointerId);
    }
  };
  viewport.onpointermove = e=>{
    if (drag) { viewport.scrollLeft = drag[0]-e.clientX; viewport.scrollTop = drag[1]-e.clientY; }
  };
  viewport.onlostpointercapture = ()=>{ drag = null; };
  return chosen;
}

function title(n) {
  return n.explanation?.title || (n.name === n.label ? words(n.name) : n.label);
}

function showInspector() {
  const n = node(selected);
  const description = n.explanation;
  const heading = el("h2","",title(n));
  heading.tabIndex = -1;
  heading.id = "step-name";
  inspector.setAttribute("aria-labelledby","step-name");
  const text = box("stack tk-purpose",
    box("row",heading,kindLabel(n),description?.author === "agent" ? el("small","","AI explanation") : ""));
  if (description?.what) text.append(el("p","",description.what));
  if (description?.next) text.append(el("p","",description.next));
  if (description?.risk) text.append(el("p","warn",description.risk));
  if (sample) text.append(el("p","tk-match","Matched checkpoint · "+sample.step+" · model step "+sample.modelStep));
  const routes = box("stack tk-routes");
  if (n.edges.length) {
    routes.append(el("span","label","Where it leads"));
    for (const e of n.edges) {
      const label = e.kind === "Route" && e.label.includes(".") ? "Route "+(n.edges.indexOf(e)+1) :
        exceptional(e) && e.label.includes(".") ? e.kind : e.label;
      const link = button(el("span","",label),()=>selectState(e.target,null,true),undefined,"link");
      link.append(glyph("M3 12h17m-6-6 6 6-6 6"),el("strong","",title(node(e.target))));
      tint(link,e.selected ? "green" : exceptional(e) ? "amber" : e.kind === "Join" ? "purple":"tone");
      if (e.selected) link.append(el("small","","Recorded"));
      routes.append(link);
    }
  }
  const body = box("tk-body",text);
  if (n.edges.length) body.append(routes);
  const raw = el("details","tk-raw",el("summary","","Technical details"),
    fields([["State",n.name],["Type",n.kind],...n.details,...n.edges.map(e=>[e.label,e.target])]));
  inspector.replaceChildren(body);
  if (run) {
    const details = showVisit(n);
    if (details) raw.append(details);
  }
  inspector.append(raw);
}

function steps() {
  const list = box("tk-list");
  for (const n of workflow.nodes) {
    const b = button(kindLabel(n),()=>selectState(n.name,null,true),n.name===selected,"tk-row");
    b.append(el("strong","",title(n)),el("small","",count(n.edges.length,"route")));
    list.append(b);
  }
  return list;
}

function checkpoints() {
  const list = box("tk-list",el("p","muted","Installed checkpoints in model order. Only named observations are matched."));
  for (const c of data.checkpoints) {
    const b = button(el("small","","Step "+c.modelStep),()=>selectState(c.name,c,true),sample===c,"tk-row");
    b.append(el("strong","",c.step),el("small","",title(node(c.name))));
    list.append(b);
  }
  return list;
}

function showContent(moveFocus) {
  let chosen;
  if (tab === "graph") chosen = drawGraph();
  else {
    const list = tab === "steps" ? steps() : run ? recordingList() : checkpoints();
    content.replaceChildren(list);
    chosen = list.querySelector('[aria-pressed=true]');
    if (chosen) list.scrollTop = chosen.offsetTop - (list.clientHeight-chosen.offsetHeight)/2;
  }
  showInspector();
  if (moveFocus) (chosen || inspector.querySelector("h2")).focus({preventScroll:true});
}

function selectState(name, record, moveFocus=false, event) {
  selected = name;
  visit = run ? record || visits(name).at(-1) : null;
  sample = run ? null : record || observations(name)[0];
  eventRow = event || run?.events.find(e=>e.visit===visit?.id && e.name===name);
  header.querySelector(".tk-pick select").selectedIndex = workflow.nodes.indexOf(node(name));
  showContent(moveFocus);
}

function loadWorkflow(f, name=f.start) {
  workflow = f;
  zoom = 1;
  fit = false;
  const choices = {graph:"Graph",steps:"Steps"};
  if (run) choices.history = "History";
  if (run || data.checkpoints.some(c=>c.workflow===f.id)) choices.timeline = "Timeline";
  if (run) choices.instructions = "Instructions";
  if (!choices[tab]) tab = "graph";
  const identity = flows.length > 1 ? picker("Select workflow",flows.map(v=>v.id),flows.indexOf(f),
    i=>loadWorkflow(flows[i])) : el("strong","",f.id);
  const select = picker("Inspect state",f.nodes.map(title),0,i=>selectState(f.nodes[i].name));
  const badges = box("row",identity,el("span","pill","v"+f.version));
  const meta = box("row tk-meta",el("small","",count(f.nodes.length,"step")+" · "+
    count(f.nodes.reduce((sum,n)=>sum+n.edges.length,0),"connection")));
  if (run) {
    badges.append(statusBadge(run.status));
    if (run.activeVisitIds?.length) badges.append(el("small","",run.activeVisitIds.length+" active"));
    meta.append(el("small","","Run #"+run.id+" · "+elapsed(run.finishedAt ?? run.updatedAt)));
    if (incomplete()) meta.append(el("small","tk-partial","Partial recording"));
  }
  else meta.append(el("small","",choices.timeline ? count(data.checkpoints.length,"matched checkpoint") : "Design only"));
  header.replaceChildren(box("stack",badges,meta),box("row tk-pick",select,themeToggle()));
  tabs.replaceChildren();
  for (const [value,name] of Object.entries(choices)) {
    const b = button(name,()=>{
      tab = value;
      for (const other of tabs.children) other.setAttribute("aria-pressed",other===b);
      showContent(false);
    },value === tab);
    tabs.append(b);
  }
  handoffs.replaceChildren();
  if (data.links.length) handoffs.append(el("span","label","App-defined handoffs"));
  for (const l of data.links) {
    const source = flow(l.workflow);
    handoffs.append(box("row",button(l.workflow+" / "+title(source.nodes.find(n=>n.name===l.name)),
      ()=>loadWorkflow(source,l.name)),glyph("M3 12h17m-6-6 6 6-6 6"),button(l.to,()=>loadWorkflow(flow(l.to)))));
  }
  selectState(name);
}

// Render instants and very short simulated rounds without rounding them to zero.
function elapsed(ms) {
  if (ms == null) return "—";
  const abs = Math.abs(ms);
  const [scale,unit] = abs >= 1000 ? [.001,"s"] : abs === 0 || abs >= 1 ? [1,"ms"] :
    abs >= .001 ? [1000,"µs"] : [1e6,"ns"];
  return (ms*scale).toLocaleString("en-US",{maximumFractionDigits:3})+" "+unit;
}

const instructions = value => BigInt(value).toLocaleString("en-US");
const duration = v => v.finishedAt == null ? "Open" : elapsed(v.finishedAt - (v.enteredAt ?? v.startedAt));
const current = name => run?.current.find(v=>v.name===name);
const incomplete = () => run.partial || run.truncated || run.tracing==="Off" ||
  run.visits.some(v=>v.attemptsTruncated || !v.name);

function showVisit(n) {
  const v = visit || current(n.name);
  if (!v) {
    inspector.append(el("p","muted tk-run","No visit to this step appears in the recording."));
    return;
  }
  const found = visits(n.name);
  const heading = box("row tk-run",statusBadge(v.status));
  if (v.id != null) {
    if (found.length > 1) heading.append(picker("Inspect visit",found.map(r=>"Visit "+r.id),
      found.indexOf(v),i=>selectState(n.name,found[i])));
    else heading.append(el("small","","Visit "+v.id));
    heading.append(el("small","",duration(v)));
  }
  if (v.branch != null) heading.append(el("small","","Branch "+v.branch));
  if (v.attemptCount) heading.append(el("small","",count(v.attemptCount,"attempt")));
  if (v.branchProgress) heading.append(el("small","",v.branchProgress.completed+" of "+v.branchProgress.total+" branches complete"));
  inspector.append(heading);
  if (v.blockReason) inspector.append(el("p","warn","Blocked · "+words(v.blockReason)));
  if (tab==="history" && eventRow) {
    const e = eventRow;
    inspector.append(box("row tk-run",el("strong","",words(e.kind)),el("small","","Event "+e.sequence+" · "+elapsed(e.at)),
      e.context ? el("small","",words(e.context.kind)+" #"+e.context.id) : "",
      e.retryAt!=null ? el("small","","Retry due at "+elapsed(e.retryAt)) : "",e.error ? statusBadge(e.error) : ""));
  }
  const entries = [["Outcome",words(v.certainty)],["Error",v.error],["Operation",v.operation],
    ["Entered",v.id == null ? null : elapsed(v.enteredAt)],["Finished",v.finishedAt == null ? null : elapsed(v.finishedAt)],
    ["Retry due",v.retryAt == null ? null : elapsed(v.retryAt)],["Wake due",v.wakeAt == null ? null : elapsed(v.wakeAt)],
    ["Instructions",v.instructions==null ? null : instructions(v.instructions)]];
  if (v.attempts?.length) {
    const attempts = el("details","tk-raw",el("summary","","Attempt history · "+v.attempts.length+" of "+v.attemptCount));
    if (v.attemptsTruncated) attempts.append(el("p","warn","Only retained attempts are shown."));
    for (const a of v.attempts) {
      const row = box("row between tk-run",el("strong","","Attempt "+a.attempt),statusBadge(a.certainty),el("small","",duration(a)));
      attempts.append(row,fields([["Start",elapsed(a.startedAt)],["End",elapsed(a.finishedAt)],["Error",a.error],
        [a.scope === "Message" ? "Latest message instructions" : "Handler instructions",
          a.instructions == null ? null : instructions(a.instructions)],
        ["Participant instructions",a.remoteInstructions == null ? null : instructions(a.remoteInstructions)],
        ["Participant time",a.remoteElapsedNanos == null ? null : elapsed(Number(a.remoteElapsedNanos)/1e6)]]));
    }
    inspector.append(attempts);
  }
  return fields(entries);
}

function recordingList() {
  const list = box("tk-list");
  const history = tab === "history", costs = tab === "instructions";
  const events = history && run.events.length;
  const rows = events ? run.events : run.visits;
  if (!rows.length) {
    list.append(el("p","muted","No "+(history?"history":"visits")+" retained in this recording."));
    return list;
  }
  if (history) {
    list.append(el("p","muted",events ? count(rows.length,"recorded event")+" · time from start" :
      "No event log available. Showing retained visits."));
    for (const e of rows) {
      const v = events ? run.visits.find(v=>v.id===e.visit) : e;
      const label = events ? words(e.kind)+(e.attempt == null ? "" : " "+e.attempt) : words(e.status);
      const name = e.name || v?.name;
      const state = name ? title(node(name)) : events ? "Execution" : "Unmapped visit";
      const b = button(el("small","",elapsed(e.at ?? e.enteredAt)),()=>selectState(name,v,true,events ? e : null),
        events ? eventRow === e : visit===v,"tk-row");
      b.disabled = !name;
      b.append(box("stack",el("strong","",state),e.target ? "→ "+title(node(e.target)) : ""),el("small","",label));
      list.append(b);
    }
    return list;
  }
  // Message samples are partial. Keep caller and participant amounts separate
  // in the inspector, and show each recorded segment only once in the chart.
  const metrics = run.visits.map(v=>{
    const values = [];
    if (v.instructions != null) values.push({value:BigInt(v.instructions),label:"Control",color:"tone"});
    for (const a of v.attempts) {
      if (a.instructions != null) values.push({value:BigInt(a.instructions),label:a.scope,color:"tone"});
      if (a.remoteInstructions != null) values.push({value:BigInt(a.remoteInstructions),label:"Participant",color:"purple"});
    }
    return values;
  });
  const sum = values => values.reduce((n,x)=>n+x.value,0n);
  const total = sum(metrics.flat());
  const end = run.finishedAt ?? run.updatedAt;
  const maximum = costs ? Number(total) : end;
  const partial = incomplete() || metrics.some(l=>!l.length || l.some(x=>x.label==="Message"));
  const caption = costs ? instructions(total)+" recorded instructions"+(partial ? " · partial samples" : "") :
    elapsed(end)+(run.finishedAt == null ? " to last update" : " elapsed")+" · dots mark brief steps";
  const key = box("row tk-key");
  function legend(text,color) { key.append(tint(el("span","",text),color)); }
  if (costs) {
    legend("Caller","tone");
    if (metrics.some(row=>row.some(m=>m.color==="purple"))) legend("Participant","purple");
  } else {
    legend("Success","green");
    legend("Failure","rose");
    legend("Wait / retry","amber");
  }
  list.append(box("row between tk-chart-head",el("p","muted",caption),key));
  if (costs && !metrics.some(m=>m.length)) {
    list.replaceChildren(el("p","muted","No instruction counts retained in this recording."));
    return list;
  }
  const axis = box("tk-axis");
  if (maximum) for (let i=0;i<=4;i++) axis.append(el("small","",costs ?
    (maximum*i/4).toLocaleString("en-US",{notation:"compact"}) : elapsed(maximum*i/4)));
  list.append(box("tk-chart-row tk-scale",el("small","","Step"),axis,el("small","",costs?"Count":"Duration")));
  let cursor = 0n;
  rows.forEach((v,i)=>{
    const label = v.name ? title(node(v.name)) : "Unmapped visit";
    const b = button(el("strong","",label),()=>selectState(v.name,v,true),v===visit,"tk-chart-row");
    b.disabled = !v.name;
    const track = box("tk-track");
    function segment(start,finish,color,hint,base=false) {
      const part = tint(box(base ? "tk-segment tk-base" : "tk-segment"),color);
      part.title = hint;
      part.setAttribute("aria-label",hint);
      const pos = n => maximum ? Math.min(100,Math.max(0,Number(n)/maximum*100)) : 0;
      part.style.left = pos(start)+"%";
      part.style.width = Math.max(0,pos(finish)-pos(start))+"%";
      track.append(part);
    }
    if (costs) {
      for (const m of metrics[i]) {
        if (m.value) segment(cursor,cursor+m.value,m.color,m.label+" · "+instructions(m.value));
        cursor += m.value;
      }
    } else {
      const wait = node(v.name)?.kind==="Wait";
      segment(v.enteredAt,v.finishedAt ?? v.updatedAt,wait?"amber":statusColor(v.status),words(v.status)+" · "+duration(v),Boolean(v.attempts.length));
      for (const a of v.attempts) segment(a.startedAt,a.finishedAt ?? a.startedAt,
        statusColor(a.certainty),"Attempt "+a.attempt+" · "+words(a.certainty)+" · "+duration(a));
      for (const e of run.events) if (e.visit===v.id && e.kind==="RetryScheduled" && e.retryAt!=null)
        segment(e.at,Math.min(end,e.retryAt),"amber","Retry scheduled after "+elapsed(e.retryAt-e.at),true);
    }
    b.append(track,el("small","",costs ? metrics[i].length ? instructions(sum(metrics[i])) : "—" : duration(v)));
    list.append(b);
  });
  return list;
}

loadWorkflow(workflow,selected);
let previousWidth = root.clientWidth;
new ResizeObserver(()=>{
  if (previousWidth === root.clientWidth) return;
  previousWidth = root.clientWidth;
  if (tab === "graph") drawGraph();
}).observe(root);
