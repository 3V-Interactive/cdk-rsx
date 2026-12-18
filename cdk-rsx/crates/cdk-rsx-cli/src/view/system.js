const fmt = value => value == null ? "Unknown" : BigInt(value).toLocaleString("en-US");
function units(value, divisor, suffix, digits = 2) {
  return value == null ? "Unknown" : (Number(value)/divisor).toLocaleString("en-US",
    {maximumFractionDigits:digits}) + suffix;
}
const ms = ns => units(ns, 1e6, " ms", 3);
const time = ns => Number(ns) >= 1e9 ? units(ns, 1e9, " s",3) : ms(ns);
const size = n => Number(n) >= 1048576 ? units(n,1048576," MiB") : units(n,1," B");
const cost = n => Math.abs(Number(n)) >= 1e9 ? units(n,1e9,"B",3) :
  Math.abs(Number(n)) >= 1e6 ? units(n,1e6,"M",3) : fmt(n);
const colors = ["--green","--purple","--tone","--amber","--rose","--cyan"];
const color = i => "var(" + colors[i % colors.length] + ")";
const stats = (...rows) => box("prof-stats",...rows.map(([name,value,detail]) =>
  box("prof-stat",el("small","",name),el("strong","",value),el("small","",detail))));
function fields(pairs) {
  const panel = el("dl","sys-fields");
  for (const [label,v] of pairs) panel.append(el("dt","",label),el("dd","num",v));
  return panel;
}
function bar(lane, start, end, paint) {
  if (end <= start) return;
  const block = el("i","");
  block.style.left = start + "%";
  block.style.width = Math.max(0, end-start) + "%";
  block.style.backgroundColor = paint;
  lane.append(block);
}
const tabs = [];
const {components,rounds} = data;
if (data.elapsedNs != null) tabs.push(["overview","Overview"],["components","Components"]);
if (rounds.length) tabs.push(["rounds","Rounds"]);
let active = data.initialTab, selected = 0, round = data.focus ?? 0;
const nav = box("prof-tabs");
const panel = box("stack");
const notes = el("details","prof-panel sys-notes",el("summary","","Coverage and units"));
for (const note of data.notes) notes.append(el("p","",note));
root.append(box("prof-nav",nav,themeToggle()),panel,notes);
function render() {
  nav.replaceChildren(...tabs.map(([id,name]) =>
    button(name,()=>{active=id; render();},id===active)));
  panel.replaceChildren();
  if (active === "rounds") return drawRound();
  const cpu = time(data.cpuNs);
  panel.append(stats(
    ["Host elapsed",time(data.elapsedNs),data.status],
    ["CPU time",cpu,data.cpuSource || "Unknown source"],
    ["Peak sampled RSS",size(data.peakRssBytes),"Resident memory"],
    ["Storage read / write",size(data.readBytes)+" / "+size(data.writeBytes),"Host counters"]
  ));
  if (Number(data.dropped) || Number(data.transportDropped) || Number(data.droppedSamples))
    panel.append(box("prof-panel sys-alert","Partial capture · "+fmt(data.retained)+" retained events · "+
      fmt(data.dropped)+" dropped · "+fmt(data.transportDropped)+" transport drops · "+fmt(data.droppedSamples)+" dropped samples"));
  if (!components.length) {
    panel.append(box("prof-panel","No component measurements in this capture."));
    return;
  }
  const timed = active === "overview";
  const lanes = box("sys-lanes");
  const inspector = box("prof-panel stack sys-detail");
  const filter = el("input","sys-filter");
  filter.placeholder = "Filter components";
  filter.setAttribute("aria-label",filter.placeholder);
  const maxEnd = Math.max(1,...components.map(c=>Math.max(0,...c.spans.map(s=>s[1]))));
  const maxCpu = Math.max(1,...components.map(c=>Number(c.cpuNs)));
  let windowNs = maxEnd;
  const caption = el("small","");
  function select(index) {
    selected = index;
    const c = components[index];
    for (const row of lanes.children) row.setAttribute("aria-pressed",Number(row.dataset.index)===index);
    inspector.replaceChildren(el("strong","",c.name),
      fields([["Exclusive CPU",time(c.cpuNs)],["Scopes",fmt(c.count)],["Summed wall",time(c.wallNs)],
        ["Spans shown",fmt(c.spans.length)]]),
      el("small","","CPU excludes nested work. Overlapping wall times cannot be added to estimate latency."));
  }
  function draw() {
    caption.textContent = timed ? "0 – "+time(windowNs)+" · retained wall spans" :
      "Exclusive CPU · maximum "+time(maxCpu);
    lanes.replaceChildren();
    for (const [i,c] of components.entries()) {
      if (!c.name.includes(filter.value.trim().toLowerCase())) continue;
      const lane = box("sys-track");
      if (timed) {
        for (const [start,end] of c.spans) bar(lane,100*start/windowNs,100*end/windowNs,color(i));
      } else if (c.cpuNs!=null) bar(lane,0,100*Number(c.cpuNs)/maxCpu,color(i));
      const row = button(el("span","",c.name.replace(/^ic\./,"")),()=>select(i),i===selected,"sys-lane");
      row.title = c.name+" · "+time(c.cpuNs)+" CPU";
      row.dataset.index = i;
      row.append(lane);
      lanes.append(row);
    }
    if (!lanes.children.length) {
      lanes.append(box("muted","No matching components"));
      inspector.replaceChildren();
    } else {
      select([...lanes.children].some(r=>+r.dataset.index===selected) ? selected : +lanes.firstChild.dataset.index);
    }
  }
  const toolbar = box("row between",filter,caption);
  if (timed && maxEnd < Number(data.elapsedNs)) toolbar.append(button("Full run",event=>{
    windowNs = windowNs===maxEnd ? Number(data.elapsedNs) : maxEnd;
    event.currentTarget.textContent = windowNs===maxEnd ? "Full run" : "Fit spans";
    draw();
  }));
  filter.oninput = draw;
  draw();
  panel.append(box("sys-grid",box("prof-panel stack",el("strong","",timed?"Component timeline":"Where the CPU went"),toolbar,lanes),inspector));
}

function drawRound() {
  const r = rounds[round];
  const title = row => "Round "+row.round+" · subnet "+row.subnet;
  const choose = picker("Recorded round",rounds.map(title),round,i=>{round=i;render();});
  const total = Math.max(1,...rounds.map(s=>Number(s.charged)));
  const strip = box("sys-strip");
  rounds.forEach((s,i)=>{
    const column = button(el("i",""),()=>{round=i;render();},i===round);
    column.title = title(s)+" · "+fmt(s.charged)+" charged";
    column.setAttribute("aria-label",column.title);
    column.firstChild.style.height = 100*Number(s.charged)/total+"%";
    if (s.remaining!=null && Number(s.remaining)<=0) column.firstChild.style.background = "var(--amber)";
    strip.append(column);
  });
  const control = box("prof-panel stack",box("row between",el("strong","","Charged instructions"),choose),strip);
  panel.append(control,stats(
    ["Charged path",cost(r.charged),"Logical instructions"],
    ["Dispatch left",cost(r.remaining),"Scheduler counter"],
    ["Guest work",cost(r.guest),"Worker sum"],
    ["Scheduling",cost(r.overhead),"Worker sum"]
  ));
  strip.scrollLeft = strip.children[round].offsetLeft - strip.clientWidth/2;
  const detail = box("prof-panel stack sys-detail",el("strong","",title(r)),
    fields([["Nominal budget",cost(r.nominal)],["Initial counter",cost(r.initial)],
      ["Charged",fmt(r.charged)],["Slices",fmt(r.slices)],["Completed",fmt(r.completed)],
      ["Heap delta",size(r.heapBytes)],["Heap limit",size(r.heapLimitBytes)]]));
  const lanes = box("sys-lanes");
  const max = Math.max(1,Number(r.nominal || 0),...r.workers.map(w=>Number(w.start)+Number(w.consumed)));
  const legend = box("row",el("small","sys-guest","Guest"),el("small","sys-overhead","Scheduling"),
    el("small","sys-dirty","Dirty copy"),el("small","","Other"));
  const hint = el("p","muted","Select a worker for exact charges. Parallel workers overlap. The chart measures instructions, not time.");
  for (const [i,w] of r.workers.entries()) {
    const track = box("sys-track");
    let offset = Number(w.start);
    const name = "Pass "+(Number(w.iteration)+1)+" · worker "+w.worker;
    const row = button(el("span","",name),()=>{
      for (const v of lanes.children) v.setAttribute("aria-pressed",v===row);
      hint.textContent = name+" · "+fmt(w.consumed)+" total · "+fmt(w.guest)+" guest · "+fmt(w.overhead)+" scheduling · "+fmt(w.dirty)+" dirty copy";
    },false,"sys-lane");
    const parts = [w.guest,w.overhead,w.dirty].map(Number);
    const end = offset+Number(w.consumed);
    bar(track,100*offset/max,100*end/max,"var(--dim)");
    if (parts.reduce((a,b)=>a+b,0)<=Number(w.consumed)) {
      for (const [j,amount] of parts.entries()) {
        if (amount>0) bar(track,100*offset/max,100*(offset+amount)/max,color([0,3,1][j]));
        offset+=amount;
      }
    }
    row.append(track);
    lanes.append(row);
  }
  const section=box("prof-panel stack",el("strong","","Worker progress · 0 to "+cost(max)),legend,lanes,hint);
  if (!r.workers.length) section.replaceChildren(el("p","","No worker details in this round export."));
  panel.append(box("sys-grid",section,detail));
  if (Number(data.droppedRounds)>0 || data.roundCount>rounds.length)
    panel.append(box("prof-panel sys-alert",rounds.length+" displayed · "+fmt(data.droppedRounds)+" dropped rounds"));
}
render();
