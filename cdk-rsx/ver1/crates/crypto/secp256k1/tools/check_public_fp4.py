#!/usr/bin/env python3
"""Independent integer oracle for exact public Fp4 source, native checked model."""
from pathlib import Path
import argparse, hashlib, json, random, subprocess
p=argparse.ArgumentParser()
p.add_argument('--rustc',type=Path,required=True)
p.add_argument('--out',type=Path,required=True)
a=p.parse_args();root=Path(__file__).resolve().parents[2]
field=root/'vendor/k256/src/arithmetic/prepared/simd4/field.rs';lanes=field.with_name('lanes.rs')
a.out.mkdir(parents=True)
source='''#[path = LANES] mod lanes;
#[path = FIELD] mod field;
use field::PublicField4 as F;
use lanes::Word;
use std::io::{self,Read};
use std::fmt::Write;
fn emit(out:&mut String,f:F) { for lane in f.to_canonical_bytes() { for byte in lane {write!(out,"{:02x}",byte).unwrap();} out.push(' '); } }
fn main() {
 let mut input=String::new();io::stdin().read_to_string(&mut input).unwrap();let mut out=String::new();
 for line in input.lines() {let t:Vec<_>=line.split_whitespace().collect();let mode=t[0];let mask:u8=t[1].parse().unwrap();let values:Vec<u32>=t[2..].iter().map(|s|s.parse().unwrap()).collect();assert_eq!(values.len(),80);
 let load=|offset:usize|F(core::array::from_fn(|limb|Word::from(core::array::from_fn(|lane|values[offset+lane*10+limb]))));let x=load(0);let y=load(40);
 emit(&mut out,x);write!(out,"{} ",x.zero_mask()).unwrap();emit(&mut out,x.normalize_weak());
 if mode=="M" {emit(&mut out,x.mul(&y));emit(&mut out,x.square());emit(&mut out,x.add(&y));emit(&mut out,x.negate(8));emit(&mut out,F::select(&x,&y,mask));write!(out,"{} ",x.add(&x.negate(8)).zero_mask()).unwrap();}out.push('\\n');
 }print!("{out}");
}
'''.replace('LANES',json.dumps(str(lanes.resolve()))).replace('FIELD',json.dumps(str(field.resolve())))
(a.out/'probe.rs').write_text(source)
command=[str(a.rustc.resolve()),'--edition=2024','-Copt-level=2','-Cdebug-assertions=yes','-Coverflow-checks=yes','-Cdebuginfo=0',str(a.out/'probe.rs'),'-o',str(a.out/'probe')]
compiler=subprocess.run(command,capture_output=True,text=True);(a.out/'compiler.stderr').write_text(compiler.stderr);assert compiler.returncode==0,compiler.stderr
P=(1<<256)-(1<<32)-977;M=(1<<26)-1;rng=random.Random(0x12826ffecafe)
def limbs(n):return[(n>>(26*i))&M for i in range(9)]+[n>>(26*9)]
def integer(v):return sum(x<<(26*i)for i,x in enumerate(v))
def pack(v):return[list(v[i%len(v)])for i in range(4)]
zero=[0]*10;full=[(1<<30)-1]*9+[(1<<26)-1]
edges=[zero,full,limbs(P),limbs(P-1),limbs(P+1),limbs((1<<256)-1),limbs(1<<256),limbs(15*P),limbs(15*P+1)]
edges += [[full[j]if(j+parity)%2 else 0 for j in range(10)]for parity in [0,1]]
for i in range(10):v=[0]*10;v[i]=full[i];edges.append(v)
cases=[]
for i,x in enumerate(edges):
 for j,y in enumerate(edges):cases.append(('M',(i+j)%16,pack([x,y,edges[(i+j)%len(edges)],zero]),pack([y,x,full,edges[(i+2*j)%len(edges)]])))
for i in range(8192):cases.append(('M',i%16,[[rng.randrange(1<<(30 if j<9 else 26))for j in range(10)]for _ in range(4)],[[rng.randrange(1<<(30 if j<9 else 26))for j in range(10)]for _ in range(4)]))
for i in range(1024):cases.append(('N',0,[[rng.randrange(62*((1<<(26 if j<9 else 22))-1)+1)for j in range(10)]for _ in range(4)],pack([zero])))
for k in range(0,63,4):cases.append(('N',0,pack([[v*j for v in limbs(P)]for j in range(k,min(k+4,63))]),pack([zero])))
payload=''.join(mode+' '+str(mask)+' '+' '.join(str(v)for pair in [x,y]for lane in pair for v in lane)+'\n'for mode,mask,x,y in cases).encode()
run=subprocess.run([str(a.out/'probe')],input=payload,capture_output=True);(a.out/'probe.stderr').write_bytes(run.stderr);assert run.returncode==0,run.stderr.decode()
outputs=run.stdout.decode().splitlines();assert len(outputs)==len(cases)
for index,((mode,mask,x,y),line)in enumerate(zip(cases,outputs)):
 tokens=line.split();position=0;xx=[integer(v)%P for v in x];yy=[integer(v)%P for v in y]
 def check(expected):
  global position
  actual=[int(v,16)for v in tokens[position:position+4]];position+=4
  assert actual==expected,(index,mode,actual,expected)
 check(xx);assert int(tokens[position])==sum(int(v==0)<<i for i,v in enumerate(xx));position+=1;check(xx)
 if mode=='M':
  check([v*w%P for v,w in zip(xx,yy)]);check([v*v%P for v in xx]);check([(v+w)%P for v,w in zip(xx,yy)]);check([(-v)%P for v in xx]);check([yy[i]if mask&(1<<i)else xx[i]for i in range(4)]);assert int(tokens[position])==15;position+=1
 assert position==len(tokens)
receipt={'result':'PASS','scope':'Exact source native scalar-array SIMD model with checked arithmetic; Python integer mod-p oracle. No actual Wasm execution or timing claim.','groups':len(cases),'multiplication_and_square_lane_checks':sum(4 for mode,*_ in cases if mode=='M'),'normalization_groups':sum(1 for mode,*_ in cases if mode=='N'),'input_sha256':hashlib.sha256(payload).hexdigest(),'output_sha256':hashlib.sha256(run.stdout).hexdigest(),'field_sha256':hashlib.sha256(field.read_bytes()).hexdigest(),'lanes_sha256':hashlib.sha256(lanes.read_bytes()).hexdigest(),'compiler_sha256':hashlib.sha256(a.rustc.resolve().read_bytes()).hexdigest(),'compiler_version':subprocess.check_output([str(a.rustc),'--version','--verbose'],text=True),'command':command,'multiply_bit_envelope':'first9 limbs <=2^30-1; top <=2^26-1; includes conservative full magnitude8 bit bounds','normalization_envelope':'strict magnitude31 coefficient envelope plus exact limbwise k*p through62*p'}
(a.out/'receipt.json').write_text(json.dumps(receipt,indent=2)+'\n');print(json.dumps(receipt,indent=2))
