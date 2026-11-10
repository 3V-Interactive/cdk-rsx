import assert from 'node:assert/strict';
export const N = 2048, SAMPLES = 32;
export const MASK = (1n << 64n) - 1n;
export const KINDS = ['ribbon','rateless','memento','set-sketch','breadcrumb','qsketch','omni-sketch','ddsketch','exaloglog','zor','aeris','graph-cutset','phobic'];
export const STARTS = Array.from({length:SAMPLES},(_,i)=>BigInt((i+1)*7919+17));
export const key = index => BigInt(index)*2n+2n;
export const value = (index,epoch=0n) => (((BigInt(index)<<17n)|(BigInt(index)>>47n))&MASK)^0xd6e8feb86659fd93n^BigInt(epoch);
export const at = (start,i) => Number(((BigInt(start)+BigInt(i)*104729n)&MASK)%BigInt(N));
const rotate=(x,n)=>((x<<n)|(x>>(64n-n)))&MASK;
// Independent short-input XXH64 specification over one LE u64 lane.
export function hash64(lane,seed=0n) {
  let h=(seed+0x27d4eb2f165667c5n+8n)&MASK;
  h^=rotate((lane*0xc2b2ae3d27d4eb4fn)&MASK,31n)*0x9e3779b185ebca87n&MASK;
  h=(rotate(h,27n)*0x9e3779b185ebca87n+0x85ebca77c2b2ae63n)&MASK;
  h^=h>>33n;h=h*0xc2b2ae3d27d4eb4fn&MASK;h^=h>>29n;h=h*0x165667b19e3779f9n&MASK;
  return h^(h>>32n);
}
export function matrix() {
  const rows=[];
  for(let kind=0;kind<KINDS.length;kind++) {
    const pair=kind===1?[[0,1,'progress-1'],[0,32,'progress-32']]:
      [3,5,8].includes(kind)?[[0,1,'estimate'],[1,32,'duplicate-32']]:
      kind===2||kind===10?[[0,1,'point'],[1,32,'range-32']]:
      kind===4?[[0,1,'point'],[1,32,'count-32']]:
      kind===6?[[0,1,'conjunction'],[0,8,'conjunction-8']]:
      kind===11?[[0,1,'cut'],[0,8,'cut-8']]:[[0,1,'query'],[0,32,'query-32']];
    for(const [mode,count,label]of pair) rows.push({kind,mode,count,label:`${KINDS[kind]}-${label}`});
  }
  rows.push({kind:3,mode:2,count:1,label:'set-sketch-joint'},
    {kind:0,mode:0,count:8,label:'ribbon-query-8'},
    {kind:2,mode:0,count:32,label:'memento-point-32'},
    {kind:4,mode:0,count:32,label:'breadcrumb-point-32'},
    {kind:6,mode:0,count:32,label:'omni-sketch-conjunction-32'},
    {kind:11,mode:0,count:32,label:'graph-cutset-cut-32'});
  assert.equal(rows.length,32);return rows;
}
export class Oracle {
  constructor({extra=false,epoch=0n,phobic=null}={}) {
    this.extra=extra;this.epoch=BigInt(epoch);this.phobic=phobic;this.indices=[...Array(N).keys(),...(extra?[N+17]:[])];
    this.fingerprints=new Map();this.weight=0;
    this.cells=Array.from({length:72},()=>({count:0,hashes:[]}));
    for(const i of this.indices) {
      const fingerprint=Number(hash64(key(i),83n)&0xfffffn);
      this.fingerprints.set(fingerprint,(this.fingerprints.get(fingerprint)??0)+1);
      this.weight+=Number(key(i)%7n+1n);
      const record=hash64(key(i),113n^0x4f6d6e6953616d70n),attrs=[i%8,Math.floor(i/8)%8,i%13];
      for(let attribute=0;attribute<3;attribute++)for(let row=0;row<3;row++) {
        const cell=this.omniCell(attrs[attribute],attribute,row);this.cells[cell].count++;this.cells[cell].hashes.push(record);
      }
    }
    for(const cell of this.cells)cell.hashes=[...new Set(cell.hashes)].sort((a,b)=>a<b?-1:a>b?1:0).slice(0,64);
  }
  omniCell(value,attribute,row) {
    const vh=hash64(BigInt(value),113n^0x4f6d6e6941747472n),domain=BigInt(attribute*3+row);
    return (attribute*3+row)*8+Number(hash64(vh,113n^0x4f6d6e6943656c6cn^(domain*0x9e3779b185ebca87n&MASK))%8n);
  }
  omni(index) {
    const selected=[];for(const [attribute,value]of [[0,index%8],[1,Math.floor(index/8)%8]])for(let row=0;row<3;row++)selected.push(this.cells[this.omniCell(value,attribute,row)]);
    const max=Math.max(...selected.map(c=>c.count));
    let intersection=selected[0].hashes;
    for(const cell of selected.slice(1)){const set=new Set(cell.hashes);intersection=intersection.filter(h=>set.has(h));}
    const truth=this.indices.filter(i=>i%8===index%8&&Math.floor(i/8)%8===Math.floor(index/8)%8).length;
    return {estimate:intersection.length*Math.max(1,max/64),intersection:intersection.length,max,truth};
  }
  graph(start,count) {
    let sum=0n;for(let i=0;i<count;i++) {const end=Number(((BigInt(start)+BigInt(i)*17n)&MASK)%63n)+1;sum+=(BigInt(end-1)<<32n)|BigInt(end);}
    return sum&MASK;
  }
  check(actual,row,start,{io=false}={}) {
    assert.ok(BigInt(actual.body_instructions)>0n);
    for(const name of ['stable_reads','stable_writes','stable_read_bytes','stable_write_bytes']) {
      assert.ok(BigInt(actual[name])>=0n);if(!io)assert.equal(BigInt(actual[name]),0n,'Primary traffic is deliberately uncollected');
    }
    const checksum=BigInt(actual.checksum),found=Number(actual.found),estimate=Number(actual.estimate),aux=Number(actual.auxiliary);
    const wanted={kind:KINDS[row.kind],count:row.count};
    if(row.kind===1) {
      assert.ok(Number(actual.work)<=row.count);assert.ok(Number(actual.state)<=2,'Rateless became exhausted/invalid');
      assert.ok(found<=64);assert.ok(checksum<=256n);return {...wanted,scope:'Bounded ongoing stream work; exact complete difference verified separately'};
    }
    if([3,5,8].includes(row.kind)&&row.mode===1) {assert.equal(checksum,0n);assert.equal(found,row.count);return {...wanted,duplicates:true};}
    if(row.kind===3&&row.mode===2) {
      assert.equal(found,1);const intersection=N/2+Number(this.extra),jaccard=intersection/(N*1.5);assert.ok(Math.abs(estimate-jaccard)<0.15);assert.ok(Math.abs(aux-intersection)<N/3);
      return {...wanted,trueJaccard:jaccard,trueIntersection:intersection,observedJaccard:estimate};
    }
    if([3,5,8].includes(row.kind)) {
      const truth=row.kind===5?this.weight:this.indices.length;
      assert.equal(found,1);assert.ok(Number.isFinite(estimate)&&Math.abs(estimate-truth)<=truth*0.25,`${row.label}: estimate ${estimate}, truth ${truth}`);
      return {...wanted,truth,estimate,relativeError:(estimate-truth)/truth,scope:'Observed 25% accuracy bound, not a deterministic guarantee'};
    }
    if(row.kind===6) {
      let sum=0,intersection=0,max=0,truth=0;for(let i=0;i<row.count;i++){const m=this.omni(at(start,i));sum+=m.estimate;intersection+=m.intersection;max+=m.max;truth+=m.truth;}
      assert.equal(found,row.count);assert.equal(estimate,sum);assert.equal(aux,intersection);assert.equal(checksum,BigInt(max));
      return {...wanted,truth,estimate:sum,scope:'Exact independently reconstructed bottom-s sample result; estimates remain approximate'};
    }
    if(row.kind===7) {
      const values=[...Array(N).keys()].map(i=>i+1);if(this.extra)values.push(5000);
      let truth=0;for(let i=0;i<row.count;i++){const p=Number(((BigInt(start)+BigInt(i)*17n)&MASK)%101n);truth+=values[Math.floor((values.length-1)*p/100)];}
      assert.equal(found,row.count);assert.ok(Math.abs(estimate-truth)<=truth*0.010001,`DDS relative bound ${estimate}/${truth}`);
      return {...wanted,truth,estimate,relativeError:(estimate-truth)/truth};
    }
    assert.equal(found,row.count);
    if(row.kind===0) {let sum=0n;for(let i=0;i<row.count;i++)sum=(sum+value(at(start,i),this.epoch))&MASK;assert.equal(checksum,sum);}
    else if(row.kind===4&&row.mode===1) {let sum=0;for(let i=0;i<row.count;i++)sum+=this.fingerprints.get(Number(hash64(key(at(start,i)),83n)&0xfffffn));assert.equal(checksum,BigInt(sum));}
    else if(row.kind===11) {assert.equal(this.extra,false,'Use individual candidate validation for cyclic graph');assert.equal(checksum,this.graph(start,row.count));}
    else if(row.kind===12) {if(this.phobic){let sum=0n;for(let i=0;i<row.count;i++)sum+=BigInt(this.phobic[at(start,i)]);assert.equal(checksum,sum);}else assert.ok(checksum<BigInt(row.count*N));}
    else assert.equal(checksum,BigInt(row.count));
    return wanted;
  }
}
export function checkDifference(actual) {
  const actualPairs=actual.map(x=>[BigInt(x.id),BigInt(x.sign)]).sort((a,b)=>a[0]<b[0]?-1:1);
  const expected=[...Array(32).keys()].map(i=>[BigInt(i),1n]).concat([...Array(32).keys()].map(i=>[BigInt(i+96),-1n]));
  assert.deepEqual(actualPairs,expected);return {sourceItems:96,targetItems:96,positive:32,negative:32,recovered:actualPairs.length};
}
export function checkGraphCandidate(result,start,{extra=false}={}) {
  const found=Number(result.found);assert.ok(found===0||found===1);
  if(!found) {assert.ok(extra,'A known singleton cut must decode at level zero');return {inconclusive:true};}
  const encoded=BigInt(result.checksum),u=Number(encoded>>32n),v=Number(encoded&0xffffffffn),end=Number(BigInt(start)%63n)+1;
  assert.ok(u<v&&v<64);assert.ok(v===u+1||(extra&&u===0&&v===63),'Candidate is absent from independent exact graph');
  assert.ok((u<end)!==(v<end),'Candidate does not cross the requested cut');
  return {u,v,prefixEnd:end};
}
export function selfTest() {
  // Official xxHash C-reference fixtures over bytes 00..07 (u64 LE).
  assert.equal(hash64(0x0706050403020100n),0x884a173614b81b8dn);
  assert.equal(hash64(0x0706050403020100n,1n),0x9d2b7c7354fe4e23n);
  assert.equal(hash64(0x0706050403020100n,0x123456789abcdef0n),0x3628c1fc52d8cfdan);
  const m=new Oracle();assert.equal(m.weight,8193);assert.equal(matrix().length,32);
  for(let i=0;i<64;i++){const q=m.omni(i);assert.equal(q.truth,32);assert.ok(q.estimate>=0);}
  assert.throws(()=>checkDifference([]));
  checkDifference([...Array(32).keys()].map(i=>({id:BigInt(i),sign:1n})).concat([...Array(32).keys()].map(i=>({id:BigInt(i+96),sign:-1n}))));
  assert.throws(()=>checkGraphCandidate({found:1,checksum:(1n<<32n)|9n},1n));
  return {rows:matrix().length,truth:N,weightedTruth:m.weight,omni:matrix().filter(x=>x.kind===6).length,status:'PASS'};
}
