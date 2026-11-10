#!/usr/bin/env python3
"""Render private-LOS evidence without mutating measured sources or raw receipts.

Final mode requires the independent audit, both image roles, all actual rows
and unchanged 91-population regression. Preview mode visibly marks incomplete
qualification. Original raw inputs are required; compact archived snapshots are
not a substitute for the complete run directories.
"""
import argparse
import base64
from decimal import Decimal
import gzip
import hashlib
import json
import os
from pathlib import Path
import shutil

PROGRAMS = ('los0', 'los4', 'los16', 'los64', 'equality8', 'selector256')
STAGES = ('randomness', 'garble', 'evaluate', 'serialize', 'parse')
FIELDS = ('raw_cost', 'whole_message_cost', 'postcheck_cost', 'page_fee_cost', 'prelude_cost')
FEATURES = {'aes-narrow', 'aes-simd', 'prg-simd', 'prg-xof4', 'prg-query-batch'}
PIC = '6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6'
LABELS = {'los0':'LOS 0', 'los4':'LOS 4', 'los16':'LOS 16', 'los64':'LOS 64', 'equality8':'Equality8', 'selector256':'Synthetic selector'}


def need(condition, message):
    if not condition:
        raise ValueError(message)


def read(path):
    return json.loads(Path(path).read_text())


def sha(path):
    return hashlib.sha256(Path(path).read_bytes()).hexdigest()


def save(path, value):
    Path(path).write_text(json.dumps(value, indent=2) + '\n')


def table(headers, rows):
    return ['| ' + ' | '.join(headers) + ' |', '| ' + ' | '.join('---' for _ in headers) + ' |',
            *('| ' + ' | '.join(map(str, row)) + ' |' for row in rows)]


def fmt(value):
    return 'pending' if value is None else f'{Decimal(value):,.1f}'


def per(row, field):
    if row is None or row.get(field) is None:
        return None
    return Decimal(row[field]) / row['batch']


def median(values):
    a = sorted(map(int, values))
    return str(a[len(a)//2] if len(a)%2 else (a[len(a)//2-1]+a[len(a)//2])//2)


def normalized_wall(w):
    return list(w) if isinstance(w, list) else [w[str(i)] for i in range(4)]


def check_maps(catalog):
    need([p['name'] for p in catalog] == list(PROGRAMS), 'Different static programs')
    walls=[]
    for t in range(64):
        i=((t & 1)<<2)|((t & 4)>>1)|((t & 16)>>4)
        j=((t & 2)<<1)|((t & 8)>>2)|((t & 32)>>5)
        x,y=2*i+1,2*j+1
        parity=(i ^ (i>>1) ^ (i>>2) ^ j ^ (j>>1) ^ (j>>2)) & 1
        walls.append([x,y,x+(parity==0),y+(parity==1)])
    for p,n in zip(catalog[:4],(0,4,16,64)):
        actual=[normalized_wall(w) for w in p['walls']]
        need(actual == walls[:n], 'Measured map differs from reproducible prefix')
        need(len({tuple(w) for w in actual}) == n, 'Duplicate wall')
    need(len({p['suite_id'] for p in catalog}) == 6, 'Program framing identities overlap')
    need([(p['and_count'],p['xor_count'],p['and_depth']) for p in catalog] ==
         [(0,0,0),(276,533,18),(703,1234,20),(2265,3527,22),(7,8,3),(255,510,8)], 'Different compiled program')
    return {'position_encoding':'x=byte&15; y=byte>>4; centre=(2*x+1,2*y+1)',
            'walls_are':'closed integer-grid segments; endpoint touch blocks; identical positions visible',
            'prefix_counts':[0,4,16,64], 'walls_64':walls,
            'programs':[{**p,'walls':[normalized_wall(w) for w in p['walls']]} for p in catalog]}


def draw_maps(path,maps):
    import matplotlib
    matplotlib.use('Agg')
    matplotlib.rcParams['svg.hashsalt']='private-los-map-v1'
    import matplotlib.pyplot as plt
    figure,axes=plt.subplots(1,4,figsize=(12,3.3),constrained_layout=True)
    for axis,n in zip(axes,(0,4,16,64)):
        axis.set_xlim(0,16);axis.set_ylim(0,16);axis.set_aspect('equal')
        axis.set_xticks((0,4,8,12,16));axis.set_yticks((0,4,8,12,16))
        axis.set_xticks(range(17),minor=True);axis.set_yticks(range(17),minor=True)
        axis.grid(which='both',color='#e3e8ed',linewidth=.5)
        for x1,y1,x2,y2 in maps['walls_64'][:n]:
            axis.plot((x1,x2),(y1,y2),color='#163c63',linewidth=2.4,
                      marker='o',markersize=2.5,zorder=3)
        axis.set_title(f'{n} public segments',fontsize=11)
        axis.tick_params(which='both',labelsize=8,length=0)
        for spine in axis.spines.values():spine.set_color('#c7ced5')
    figure.savefig(path,format='svg',metadata={'Date':None,'Creator':'private-los report generator'})
    plt.close(figure)


class Run:
    def __init__(self, path, preview=False, structural=False):
        self.path=Path(path)
        self.artifact=read(self.path/'artifact.json')
        self.host=read(self.path/'host-receipt.json')
        self.catalog=read(self.path/'catalog.json')
        self.checks=read(self.path/'correctness.json')
        self.maps=check_maps(self.catalog)
        need(read(self.path/'session/receipt.json')['binarySha256'] == PIC, 'Different PocketIC binary')
        need(set(self.artifact['features']) == FEATURES | ({'instrumentation'} if structural else set()), 'Different image feature set')
        need(self.checks['status'] == 'PASS' and self.checks['full_byte_records'] == 48, 'Full-byte target qualification incomplete')
        self.complete=(self.path/'results.json').exists()
        if self.complete:
            self.data=read(self.path/'results.json')
            need(self.data['status'] == 'PASS', 'Run did not pass')
            rows=self.data.get('rows',[])
            if structural:
                need(self.data['performance_rows'] == [], 'Counter image emitted cost rows')
        else:
            need(preview and not structural, 'Run not complete')
            rows=[json.loads(line) for line in (self.path/'rows.jsonl').read_text().splitlines()]
            self.data={'status':'PREVIEW','rows':rows}
        self.rows={}
        controls=[]
        blocked=[]
        for row in rows:
            if row['status'] == 'BLOCKED':
                blocked.append(row)
                need(all(row.get(k) is None for k in ('actual_ot_cost','raw_cost','whole_message_cost','generated_ot_count','check_ot_count','base_ot_count','sent_payload_bytes','received_payload_bytes','rounds')), 'Invented actual IC OT cost')
                continue
            need(row['status']=='MEASURED' and row['sample_count']==len(row['samples'])==2, 'Failed or different sample population')
            need(row['artifact_hash']==self.artifact['wasmSha256'], 'Mixed row artifact')
            need(set(row['artifact_features'])==set(self.artifact['features']), 'Mixed row features')
            for sample in row['samples']:
                need(sample['ok'] and sample['reply']['ok'] and sample['endpoint']['memoryDetailsAvailable'], 'Incomplete successful sample')
            for field,source in [('raw_cost',('reply','body_instructions')),('postcheck_cost',('reply','check_instructions')),('prelude_cost',('reply','prelude_instructions')),('whole_message_cost',('endpoint','instructions')),('page_fee_cost',('endpoint','pageAccessInstructions'))]:
                need(row[field]==median(s[source[0]][source[1]] for s in row['samples']), 'Changed sample median')
            if row['stage']=='empty-harness':
                controls.append(row)
            else:
                key=(row['program'],row['stage'],row['batch'])
                need(key not in self.rows, 'Duplicate population')
                self.rows[key]=row
        self.counts={'body_rows':len(self.rows),'harness_rows':len(controls),'blocked_rows':len(blocked),
                     'body_samples':sum(r['sample_count'] for r in self.rows.values())}
        if self.complete and not structural:
            need(self.counts=={'body_rows':90,'harness_rows':90,'blocked_rows':36,'body_samples':180}, 'Wrong primary matrix')
            need(set(self.rows)=={(p,s,n) for p in PROGRAMS for s in STAGES for n in (1,10,100)}, 'Different actual sizes')
        for key,row in self.rows.items():
            p=self.catalog[PROGRAMS.index(key[0])]
            need(row['suite_id']==p['suite_id'] and row['logical_ot_count']==p['live_bob_bits']*row['batch'], 'Changed circuit/OT metadata')
            for field in ('request_payload_bytes','reply_payload_bytes','request_framing_bytes','reply_framing_bytes'):
                need(row[field]==int(p[field])*row['batch'], 'Payload byte count differs from constructed program')
        for p in PROGRAMS:
            for n in (1,10,100):
                rows=[self.rows[p,s,n] for s in STAGES if (p,s,n) in self.rows]
                if rows:
                    need(all([q['reply']['checksums'] for q in row['samples']]==[q['reply']['checksums'] for q in rows[0]['samples']] for row in rows), 'Stage outputs differ')

    def row(self,p,s,n=100):
        return self.rows.get((p,s,n))


def regression(path,baseline):
    current=read(Path(path)/'results.json')
    prior=read(baseline)
    need(current['status']=='PASS' and prior['status']=='PASS','GC regression incomplete')
    def rows(data):
        return {(r['benchmark'],r['batch'],r['prg_bytes']):r for r in data['rows'] if r['status']=='MEASURED' and not r['benchmark'].endswith('.empty-harness')}
    a,b=rows(current),rows(prior)
    need(a.keys()==b.keys() and len(a)==91,'Changed original GC matrix')
    for key,row in a.items():
        need(all(row[f]==b[key][f] for f in ('raw_cost','whole_message_cost','page_fee_cost')),'Changed original GC costs')
        need([s['reply']['checksums'] for s in row['samples']]==[s['reply']['checksums'] for s in b[key]['samples']],'Changed original GC output')
    return {'status':'PASS','actual_populations':91,'fields_identical':['raw_cost','whole_message_cost','page_fee_cost'],
            'artifact':read(Path(path)/'artifact.json'),'results_sha256':sha(Path(path)/'results.json'),'baseline_results_sha256':sha(baseline)}


def ot_reference(path):
    out=[]
    for label,n in [('chosen-8',8),('chosen-80',80),('chosen-800',800),('chosen-8000',8000),('base128',None),('noop',None)]:
        directory=Path(path)/label
        r=read(directory/'receipt.json')
        records=[json.loads(line) for line in (directory/'stdout.jsonl').read_text().splitlines()]
        need(r['passed'] and r['error'] is None and r['ic_instruction_count'] is None,'WASI OT reference failed or mislabeled')
        need(len(records)==1 and records[0]['ok'],'OT reference output check failed')
        if n is not None:need(records[0]['logical_ots']==n and r['selected_logical_count']==n,'Different OT reference population')
        else:need(r['selected_control']==label,'Different OT control')
        out.append({'label':label,'count':n,'receipt_sha256':sha(directory/'receipt.json'),'receipt':r,'record':records[0],
                    'scope':'Whole Wasmtime fuel; both parties cold setup/checks/stdout; no subtraction or IC conversion',
                    'qualification':'Independent audit plus receipted execution' if n in (8,80,800) else 'Additional receipted reproduction/control; outside initial three-cell independent audit'})
    return out


def verify_audit(path,primary,counter,native):
    a=read(path)
    need(a['status']=='PASS','Independent IC audit incomplete')
    need(a['primary']['results_sha256']==sha(primary.path/'results.json'),'Audit references different primary result')
    for key in ('wasm_sha256','manifest_sha256'):
        name={'wasm_sha256':'wasmSha256','manifest_sha256':'manifestSha256'}[key]
        need(a['primary']['artifact'][key]==primary.artifact[name], 'Primary audit artifact differs')
        need(a['structural']['artifact'][key]==counter.artifact[name], 'Structural audit artifact differs')
    need(a['structural']['role']=='instrumented-correctness-only' and a['structural']['performance_rows']==0,'Wrong counter audit role')
    need(a['native']['reference_sha256']==sha(native),'Native audit reference differs')
    need(a['native']['independent_full_byte_records']==48 and a['native']['independent_full_bytes_compared']==943360,'Independent byte proof incomplete')
    need(a['primary']['traces']['trace_count']==770 and a['structural']['traces']['trace_count']==48,'Incomplete trace populations')
    return a


def link(path,output):
    return os.path.relpath(path,Path(output).parent).replace(os.sep,'/')


def selector_comparison(primary,n=100):
    data={'actual_n':n,'reference':'synthetic-selector256; LOS preprocessing unmeasured','programs':{}}
    for name in ('los4','los16','los64'):
        data['programs'][name]={}
        for stage in ('garble','evaluate'):
            row=primary.row(name,stage,n);reference=primary.row('selector256',stage,n)
            if row is None or reference is None:return None
            ratio=Decimal(row['raw_cost'])/Decimal(reference['raw_cost'])
            data['programs'][name][stage]={'numerator':row['raw_cost'],'denominator':reference['raw_cost'],
                'ratio':str(ratio),'percent_higher':str((ratio-1)*100)}
    four=primary.row('los4','randomness',n);selector=primary.row('selector256','randomness',n)
    if four is None or selector is None:return None
    data['four_wall_randomness_body']={'numerator':four['raw_cost'],'denominator':str(n)}
    data['selector_randomness_body']={'numerator':selector['raw_cost'],'denominator':str(n)}
    for name in ('los4','selector256'):
        p=primary.catalog[PROGRAMS.index(name)]
        data['programs'].setdefault(name,{})['request_payload_bytes']=int(p['request_payload_bytes'])
        data['programs'][name]['random_material_bytes']=16*(1+p['live_alice_bits']+p['live_bob_bits']+int(p['needs_constant']))
    return data


def evidence_index(args,primary,counter,audit,comparison=None):
    root=args.curate
    output=root/'README.md'
    dated=args.report or Path('research/crypto/benchmarks/2026-10-31-private-los.md')
    initial_data=' and [initial results](initial-baseline/selected-results/results.json.gz)' if comparison else ''
    initial_audit=', [initial audit](review/actual-audit.json)' if comparison else ''
    initial_counter=' and [initial counter proof](initial-baseline/counter-checks/correctness.json.gz)' if comparison else ''
    return '\n'.join([
        '# Private LOS evidence index','',
        'The [dated report]('+link(dated,output)+') owns the measurement tables and conclusions. '
        'This archive retains the selected shared-workspace run, the initial per-query-workspace baseline, independent proofs and separate reference controls.','',
        '- [Exact costs and comparison numerators](cost-summary.json); [selected results](selected-results/results.json.gz)'+initial_data+'.',
        '- [Map endpoints and program contracts](maps.json), [map drawing](maps.svg) and [generated circuit](source/generated/programs.rs).',
        '- [Selected independent audit](review/'+args.audit.name+')'+initial_audit+', [geometry/source review](review/independent-review.md) and [publication checks](publication-checks.json).',
        '- [Selected counter proof](counter-checks/correctness.json.gz)'+initial_counter+'; counter images supply no performance rows.',
        '- [Original 91-case execution repeat](algorithm-regression/results.json.gz); [separate WASI OT receipts](ot-reference-repeat/) and [exact reproduction module](ot-reference-repeat/reproduction.wasm.gz).',
        '- [Native-reference receipt](native-reference-receipt.json), [original/selected binary mappings](native/binary-mappings.json) and [frozen compiler proof](compiler.md).',
        '- [Measured source snapshots](source/measured/), [host snapshot](source/host/), [complete source hash index](source/source-archive-index.json.gz) and [debug/source path index](source/debug-sources-index.json.gz).',
        '- [Full trace hash indexes](all-trace-hashes.json.gz), representative captures under each run directory and [retained-file hashes](file-index.json).',
        '- [Frozen report and curation generator](report_private_los.py).','',
        'Selected primary/counter qualification covers 90 actual N1/10/100 populations and 818 complete traces. '
        'Actual IC OT and the full private protocol remain blocked. WASI fuel covers the standalone reference fixture and is never translated into IC instructions or combined with circuit stages.','',
        'This is a compact, partial repository reproduction snapshot. Full SDK/debug/source archives and most raw captures remain at `'+str(args.run.resolve())+'`; the indexes retain their exact hashes and original paths. '
        'Replaying complete raw audits requires those local originals. Rebuilding elsewhere requires the pinned SDK/compiler/dependencies and fresh canonical artifacts. '
        'The compact snapshots do not form a standalone full build closure, and recorded absolute paths are historical mappings, not fresh build receipts.','',
        'Current guide changes postdate measurement. Native/reference generation, canonical builds and host-runner commands were qualified separately; no new end-to-end packaging-script execution is claimed.',''])


def render(args,primary,counter,audit,reg,ot,output=None,comparison=None):
    output=output or args.out/'private-los-report.md'
    src=args.run
    def evidence(raw):
        raw=Path(raw)
        if not args.curate:
            return raw
        if raw==args.native:return args.curate/'native-reference.json.gz'
        if raw==args.native_receipt:return args.curate/'native-reference-receipt.json'
        mappings=[(primary.path,Path('selected-results')),(args.audit.parent,Path('review'))]
        if counter:mappings.append((counter.path,Path('counter-checks')))
        if args.comparison:mappings.append((args.comparison,Path('initial-baseline/selected-results')))
        mappings.append((args.run,Path()))
        target=None
        for source,prefix in mappings:
            try:target=args.curate/prefix/raw.relative_to(source);break
            except ValueError:pass
        if target is None:return raw
        if target.exists():
            return target
        if target.with_name(target.name+'.gz').exists():
            return target.with_name(target.name+'.gz')
        return raw
    data_root=args.curate if args.curate else args.out
    lines=['# Private two-dimensional LOS — static circuit costs','',f'Fixture: {args.label}.','']
    if args.preview:
        lines+=['PREVIEW — qualification is incomplete; pending cells are unmeasured. This is a scratch draft, not a published result.','']
    los64g=primary.row('los64','garble');los64e=primary.row('los64','evaluate')
    lines+=[f"The four public maps compile to 0/276/703/2,265 ANDs. At actual N100, the 64-wall circuit uses {fmt(per(los64g,'raw_cost'))} garbling and {fmt(per(los64e,'raw_cost'))} evaluation body instructions per query. "
            'These are separate circuit stages through one generic runtime; actual IC OT and the full private protocol remain blocked.', '',
            'Cost tables use actual IC instructions per query, obtained by dividing the measured cohort by its actual N. N1 is a separate measurement; N10 and N100 are actual bulk cohorts. '
            'Each body and independent empty harness has two freshly reconstructed deterministic samples. Values are rounded to 0.1; exact integer numerators, denominators and every sample remain in '
            f'[cost-summary.json]({link(data_root/"cost-summary.json",output)}) and raw results. No harness subtraction, component-summed total, page-fee addition or extrapolation is used. N1000 was not measured.', '',
            'Position bits 0..3 encode x and 4..7 encode y. Tile centres are (2x+1,2y+1); wall vertices are doubled integer grid points. Walls are closed, endpoint touch blocks, and identical positions are visible. '
            'The maps contain exact 0/4/16/64 prefixes of one nonduplicate distributed unit-segment set. [maps.json]('+link(data_root/'maps.json',output)+') preserves every endpoint and program descriptor.', '']
    lines += ['![Exact public wall maps]('+link(data_root/'maps.svg',output)+')', '', 'Coordinate axes and pale grid lines are guides; only dark segments are walls.', '']
    measured=selector_comparison(primary)
    if measured:
        p=measured['programs'];g=lambda name:Decimal(p[name]['garble']['ratio']);e=lambda name:Decimal(p[name]['evaluate']['ratio'])
        higher=lambda name,stage:f"{Decimal(p[name][stage]['percent_higher']):.2f}%"
        four_random=Decimal(measured['four_wall_randomness_body']['numerator'])/measured['actual_n']
        selector_random=Decimal(measured['selector_randomness_body']['numerator'])/measured['actual_n']
        lines += [f"At actual N100, the four-wall direct circuit has nearly the selector's gate-stage cost: garbling is {higher('los4','garble')} higher and evaluation {higher('los4','evaluate')} higher. "
            f"The 16-/64-wall circuits use {g('los16'):.2f}×/{g('los64'):.2f}× its garbling body and {e('los16'):.2f}×/{e('los64'):.2f}× its evaluation body. "
            f"Direct four-wall LOS needs {p['los4']['request_payload_bytes']:,} rather than {p['selector256']['request_payload_bytes']:,} request payload bytes and {fmt(four_random)} rather than {fmt(selector_random)} measured randomness body instructions per query "
            f"({p['los4']['random_material_bytes']:,} versus {p['selector256']['random_material_bytes']:,} PRG material bytes). "
            'Thus the four-wall circuit is close in garble/evaluate cost with smaller requests and randomness work; larger maps require substantially more gate work. '
            'The selector excludes LOS preprocessing and is only an arbitrary-input comparator. These stage measurements establish no overall protocol winner.','']
    lines+=table(['Program','Walls','AND','XOR','AND depth','Declared A/B','Live A/B'],[
        [LABELS[p['name']],len(p['walls']),f"{p['and_count']:,}",f"{p['xor_count']:,}",p['and_depth'],f"{p['alice_bits']}/{p['bob_bits']}",f"{p['live_alice_bits']}/{p['live_bob_bits']}"] for p in primary.catalog])
    lines+=['','The empty map folds to constant true: zero gates and zero logical OT, with one random active false-wire label whose output meaning is complemented. This does not expose the delta. '
            'Equality8 and the 255-AND/510-XOR selector use the identical generic runtime. The selector receives arbitrary synthetic 256-bit Alice data; it is not a LOS implementation, does not construct a visibility mask, and excludes preprocessing.','',
            'Payloads are exact constructed circuit adapter bytes per query. The request contains live Alice labels, optional constant label and 32 bytes per AND. The reply is one 16-byte label. '
            'Each direction adds an actual 84-byte header. No party transport is executed; sent/received network bytes and rounds stay null.','']
    lines+=table(['Program','Request payload','Request frame','Reply payload/frame','Logical OT N1/N10/N100'],[
        [LABELS[p['name']],f"{int(p['request_payload_bytes']):,}",f"{int(p['request_payload_bytes'])+84:,}",'16 / 100',f"{p['live_bob_bits']} / {10*p['live_bob_bits']} / {100*p['live_bob_bits']}"] for p in primary.catalog])
    lines+=['','All programs declare eight Bob bits. Only the empty map has zero live Bob inputs. Actual OT cost, generated/check/base OT counts and private-protocol communication are null, including when logical OT is zero. '
            'A distinct BLAKE3 application descriptor binds each exact program, map, liveness and positional request contract in the unchanged header; the underlying GC construction suite remains separate.','',
            'Inputs, output buffers, workspaces, AES schedules, shared session prefix and public descriptor preparation precede body timers. Randomness measures per-query stream construction and actual fill into prepared material. '
            'Garbling consumes previously filled material and includes scratch wiping. Evaluation uses staged garblings and fixture-only locally selected Bob labels, without OT. Serialization writes both actual frames; parsing borrows both frames and validates routes and lengths.','',
            'Postcheck costs depend on the staged phase: they complete remaining stages, evaluate the parsed frame, check complete returned-label bytes, decode through Alice and run independent ordinary i64 geometry. '
            'They are neither a pure Alice/Bob phase nor a second protocol. Whole checked-update costs include wrappers, postchecks, reply serialization and page fees. Page columns are already included in whole; Counter 0 also includes any charges between its probes. '
            'Whole costs below belong to these checked fixture endpoints, not the full private protocol.','']
    if comparison:
        lines += ['The selected sequential fixture reuses one cleared Alice workspace and one cleared Bob workspace for the cohort. Every query still retains fresh material, its own private output map, garbling and output buffers. The initial fixture retained two workspaces per query. Circuit gates, fresh query domains, bytes, outputs and logical work are identical; differences include scratch layout and actual page admissions.', '',
                  'Matched initial → selected fixture, actual N100:', '']
        values=[]
        for p in PROGRAMS:
            for stage in ('garble','evaluate'):
                before=comparison.row(p,stage);after=primary.row(p,stage)
                pair=lambda f:fmt(per(before,f))+' → '+fmt(per(after,f))
                values.append([LABELS[p],stage,pair('raw_cost'),pair('whole_message_cost'),pair('page_fee_cost')])
        lines += table(['Program','Stage','Body/query','Whole/query','Page/query'],values)+['',
            'Observed committed capacity after each actual N100 garble call (initial → selected):', '']
        lines += table(['Program','Committed 64KiB pages','Committed capacity bytes'],[
            [LABELS[p],str(comparison.row(p,'garble')['wasm_pages'])+' → '+str(primary.row(p,'garble')['wasm_pages']),
             f"{int(comparison.row(p,'garble')['heap_capacity_bytes']):,} → {int(primary.row(p,'garble')['heap_capacity_bytes']):,}"] for p in PROGRAMS])+['',
            'These are page-authority committed capacities observed outside timing, including preceding allocations and runtime/Store/control ownership. They are not peak live heap. The reuse improvement changes scratch allocation/layout and page admission; it does not introduce a new gate kernel.', '']
    titles={'randomness':'Fresh query randomness','garble':'Garbling from prepared material','evaluate':'Evaluation from prepared garbling','serialize':'Serialize request and reply frames','parse':'Parse request and reply frames'}
    for stage in STAGES:
        lines+=[titles[stage]+':','']
        values=[]
        for p in PROGRAMS:
            for n in (1,10,100):
                row=primary.row(p,stage,n)
                values.append([LABELS[p],n,*(fmt(per(row,f)) for f in FIELDS)])
        lines+=table(['Program','Actual N','Body/query','Whole/query','Postcheck/query','Page/query','Prelude/query'],values)+['']
    lines+=['The same-runtime Equality8 rows above are the phase comparison. The retained specialized Equality8 reference reports 65,817.3 garble and 29,043.1 evaluate body instructions per query at actual N1000. '
            'That older garble body includes fresh per-query PRG construction/fill; this garble phase uses staged RandomMaterial. The specialized evaluator also uses a different fixed circuit adapter. '
            'Those older values are source-scope context, not a matched direct speed ratio or a combined LOS cost.','',
            'Qualification: native tests pass six runtime tests, eight independent integration tests including all 262,144 plaintext position pairs across the four maps, and three benchmark tests. '
            'The optimized installed image checks all 48 complete request/reply frame records against portable native bytes and independent geometry. A separate instrumented image checks exact compiled gates and four Alice/two Bob hashes per AND; it produces no performance rows. '
            'The ordinary native/target differential shares runtime source. The independent audit separately reconstructs all 48 records (943,360 bytes) with Python integer Half-Gates, OpenSSL AES and Node noble BLAKE3. It reconciles 770 primary and 48 counter traces. The optional narrow AES constant-time claim retains its supported-engine hardware register-swizzle assumption; no universal-host timing guarantee is added.','']
    if audit:
        lines+=['The [independent actual-IC audit]('+link(evidence(args.audit),output)+') passes for the exact primary/counter images and native-reference hashes. The only sample difference is 45 whole-update instructions when a fixture-ID Wire varint grows by one byte; bodies, postchecks, preludes and page fees remain identical.','']
    elif args.preview:
        lines+=['Independent primary/counter audit: pending.','']
    if reg:
        lines+=['The original 91-population GC matrix was rerun using its unchanged prepared artifact. All outputs and raw-body/whole/page cost fields match the frozen baseline exactly. '
                'This is a fresh execution regression, not a rebuild of a different original benchmark.','']
    if ot:
        lines+=['The pinned malicious-OT reference was also repeated at actual 8/80/800/8000 logical OTs, plus separate base128 and no-op controls, under wasm32 WASI. These are Wasmtime fuel for the entire standalone fixture, including setup, tests, output checks and stdout. '
                'Fuel includes both parties cold setup and checks; it is not IC instructions and is never subtracted or added to these circuit-stage costs. All six runs pass; IC integration remains blocked. The repeated WASI module has SHA256 `61025a9915de9e562bb269d028970a461c74513fba1143ed93a8aae429dd0f9f`; this is a fresh reproduction, distinct from the original `a47b57b2` module and its frozen fuel receipts.','']
        values=[]
        for r in ot:
            record=r['record']
            transport=record.get('total_transport_bytes',record.get('transport_bytes'))
            mask=record.get('chosen_mask_payload_bytes')
            values.append([r['label'],f"{r['receipt']['wasmtime_fuel_consumed']:,}",f"{transport:,}" if transport is not None else 'unreported',
                f"{mask:,}" if mask is not None else 'unreported',str(record.get('base_ots','—'))+' / '+str(record.get('internal_ots','—'))])
        lines+=table(['Standalone population','Whole WASI fuel','Fixture transport bytes','Chosen-mask payload','Base/internal OTs'],values)+['',
            'The original audit covered chosen 8/80/800; the selected-run audit also checks all six receipts separately. Chosen 8000, base128 and noop are additive WASI reproductions/controls and do not qualify an IC OT adapter.','']
    manifest=read(primary.artifact['manifestPath'])
    wasm=next(r for r in manifest['outputs'] if r['path'].endswith('.wasm') and not r['path'].endswith('.raw.wasm'))
    lines+=['Frozen image identity:','']
    lines+=table(['Image','Prepared Wasm SHA256','Bytes','Features'],[
        ['Primary',f"`{primary.artifact['wasmSha256']}`",f"{wasm['bytes']:,}",', '.join(primary.artifact['features'])],
        *([['Counter',f"`{counter.artifact['wasmSha256']}`",'separate image',', '.join(counter.artifact['features'])]] if counter else [])])+['',
        f"SDK `{primary.host['source']['sdk_commit']}`; factory parent `{primary.host['source']['factory_commit']}`. Exact archived source receipts identify local additions beyond the parent commit. "
        f"PocketIC normal13 SHA256 `{PIC}`. The primary image has no instrumentation. Host invocation durations are diagnostics; runtime wall median/p95, peak live heap, IC OT costs and network metrics remain unmeasured. "
        'Out-of-window committed page capacity is not peak live heap.','',
        'The curated archive retains all results, byte proofs, exact introduced-source/generated-circuit snapshots, prepared modules, representative captures and full trace/source hash indexes. Raw evidence remains at `'+str(src.resolve())+'`, with complete canonical artifacts/source archives, native-reference receipts, setup/body/control/noop traces, cycle snapshots and owned-session receipts. '
        'Canonical receipt absolute paths preserve their original build meaning; curation does not reinterpret them as fresh builds. '+
        ('[Native binary mappings]('+link(data_root/'native/binary-mappings.json',output)+') distinguish the saved original binary from the later binary at its reused absolute path.'
         if args.curate else 'The native receipt identifies the selected reference binary; this report-only replay creates no binary archive.'),'',
        'This is a partial repository reproduction snapshot: full SDK/debug/source archives and most raw captures remain local at the indexed original paths. Compact source snapshots are not a standalone full build closure. Replaying those complete raw audits requires the local originals; rebuilding elsewhere requires the pinned SDK/compiler/dependencies and fresh canonical artifacts. Current API/documentation edits postdate measurement and do not constitute a rerun of an end-to-end packaging script.', '',
        'Evidence: [primary results]('+link(evidence(primary.path/'results.json'),output)+'), [catalog]('+link(evidence(primary.path/'catalog.json'),output)+'), [correctness]('+link(evidence(primary.path/'correctness.json'),output)+'), '
        '[native receipt]('+link(evidence(args.native_receipt),output)+'), [source review]('+link(evidence(src/'review/independent-review.md'),output)+').','']
    return '\n'.join(lines)


def curate(args,primary,counter,comparison=None):
    dest=args.curate
    need(not dest.exists(),'Curation directory must be fresh')
    dest.mkdir(parents=True)
    index=[]
    def keep_bytes(data,target,source=None,encoding=None,original_sha=None):
        target=dest/target;target.parent.mkdir(parents=True,exist_ok=True)
        need(not target.exists(),'Repeated curated file: '+str(target))
        target.write_bytes(data)
        entry={'source':str(source.resolve()) if source else None,'target':str(target.relative_to(dest)),
               'bytes':len(data),'sha256':sha(target)}
        if encoding:entry.update(encoding=encoding,uncompressed_sha256=original_sha)
        index.append(entry)
    def copy(source,target):keep_bytes(source.read_bytes(),target,source)
    def compressed(source,target):
        keep_bytes(gzip.compress(source.read_bytes(),mtime=0),target,source,'gzip; original bytes unchanged',sha(source))
    def compact_json(value,target):
        raw=(json.dumps(value,indent=2)+'\n').encode()
        keep_bytes(gzip.compress(raw,mtime=0),target,encoding='gzip; generated index',original_sha=hashlib.sha256(raw).hexdigest())
    selected_captures={
        'los0-garble-n1-s0-body','los4-garble-n100-s0-body','los16-garble-n100-s0-body',
        'los64-randomness-n100-s0-body','los64-garble-n100-s0-body','los64-evaluate-n100-s0-body',
        'los64-serialize-n100-s0-body','los64-parse-n100-s0-body',
        'equality8-garble-n100-s0-body','equality8-evaluate-n100-s0-body',
        'selector256-garble-n100-s0-body','selector256-evaluate-n100-s0-body',
        'los64-garble-n100-s0-harness','los64-garble-n100-s0-body-setup',
        'byte-probe-24','byte-probe-25','noop-s0'}
    all_hashes={}
    original_counter=Run(args.run/'counter-checks',structural=True) if comparison else None
    run_inputs=[('selected-results',primary.path,selected_captures),
            ('counter-checks',counter.path,{'byte-probe-24','byte-probe-25'}),
            ('algorithm-regression',args.run/'algorithm-regression',{'g045-s0-body','g045-s0-body-setup','g049-s0-body'})]
    if comparison:
        run_inputs.append(('initial-baseline/selected-results',comparison.path,{'los64-garble-n100-s0-body','los64-evaluate-n100-s0-body'}))
        run_inputs.append(('initial-baseline/counter-checks',original_counter.path,{'byte-probe-24'}))
    for label,run_path,captures in run_inputs:
        hashes=[]
        for source in sorted(run_path.rglob('*')):
            if not source.is_file() or '.generated' in source.parts or source.name=='pocket-ic':continue
            rel=source.relative_to(run_path)
            if rel.parts[0]=='traces':
                hashes.append({'path':str(rel),'bytes':source.stat().st_size,'sha256':sha(source)})
                if rel.parts[1] not in captures:continue
            if source.suffix in ('.json','.jsonl','.csv') and source.stat().st_size>200000:
                compressed(source,Path(label)/(str(rel)+'.gz'))
            else:copy(source,Path(label)/rel)
        all_hashes[label]={'raw_directory':str(run_path.resolve()),'files':hashes,
                           'trace_count':sum(row['path'].endswith('/trace.json.gz') for row in hashes)}
    compact_json(all_hashes,'all-trace-hashes.json.gz')
    artifact_inputs=[('selected-artifact',primary.artifact),('counter-artifact',counter.artifact)]
    if comparison:
        artifact_inputs.append(('initial-baseline/selected-artifact',comparison.artifact))
        artifact_inputs.append(('initial-baseline/counter-artifact',original_counter.artifact))
    for label,artifact in artifact_inputs:
        directory=Path(artifact['manifestPath']).parent
        for source in sorted(directory.iterdir()):
            if not source.is_file() or source.name.endswith(('.raw.wasm','.stripped.raw.wasm','.wasm-tool','.source-before.json','.source-archive.json.gz','.debug-sources.json.gz')):continue
            if source.suffix in ('.json','.mjs','.mts','.ts','.txt','.wasm','.gz') or source.name.endswith('SHA256SUMS'):
                if source.stat().st_size>200000 and source.suffix=='.json':compressed(source,Path(label)/(source.name+'.gz'))
                else:copy(source,Path(label)/source.name)
    # Keep the exact small source closure introduced by this task, and full
    # source hash indexes. Full SDK/debug archives remain at their recorded raw
    # paths instead of duplicating roughly 180 MiB of existing dependencies.
    artifact_dir=Path(primary.artifact['manifestPath']).parent
    stem=Path(primary.artifact['manifestPath']).name.removesuffix('.manifest.json')
    for suffix in ('source-archive','debug-sources'):
        archive_path=artifact_dir/(stem+'.'+suffix+'.json.gz')
        archive=json.loads(gzip.decompress(archive_path.read_bytes()))
        records=archive['files']
        compact_json({'original_archive':str(archive_path.resolve()),'archive_sha256':sha(archive_path),
            'files':[{k:v for k,v in record.items() if k!='contents_base64'} for record in records]},
            'source/'+suffix+'-index.json.gz')
        for record in records:
            path=record['path']
            wanted=(suffix=='source-archive' and (path.startswith('crypto/algo/private-los/') or path.startswith('crypto/bench/private-los/') or path in ('crypto/Cargo.toml','crypto/Cargo.lock')))
            generated=(suffix=='debug-sources' and path.endswith('/out/programs.rs') and '/cdk-rsx-crypto-private-los/' in path)
            if not wanted and not generated:continue
            data=base64.b64decode(record['contents_base64'])
            need(len(data)==record['bytes'] and hashlib.sha256(data).hexdigest()==record['sha256'],'Invalid source archive record')
            target=Path('source/generated/programs.rs') if generated else Path('source/measured')/path
            keep_bytes(data,target,source=archive_path)
    if comparison:
        original=Path(comparison.artifact['manifestPath'])
        archive_path=original.with_name(original.name.removesuffix('.manifest.json')+'.source-archive.json.gz')
        archive=json.loads(gzip.decompress(archive_path.read_bytes()))
        record=next(row for row in archive['files'] if row['path']=='crypto/bench/private-los/canister/src/fixture.rs')
        data=base64.b64decode(record['contents_base64'])
        need(hashlib.sha256(data).hexdigest()==record['sha256'],'Initial fixture source snapshot differs')
        keep_bytes(data,'initial-baseline/source/fixture.rs',source=archive_path)
        if args.comparison_audit:
            prior=read(args.comparison_audit)
            need(prior['status']=='PASS' and prior['primary']['results_sha256']==sha(comparison.path/'results.json'),'Wrong initial independent audit')
            copy(args.comparison_audit,'initial-baseline/review/actual-audit.json')
    for record in primary.host['source']['files']:

        source=Path(record['path'])
        need(sha(source)==record['sha256'],'Measured host source changed before curation: '+str(source))
        copy(source,Path('source/host')/source.relative_to(args.run.resolve().parents[1]))
    for source,name in [(args.native,'native-reference.json'),(args.native_receipt,'native-reference-receipt.json'),*[(args.run/name,name) for name in ('compiler.md','runtime.md','bench.md')]]:
        if source.stat().st_size>200000:compressed(source,name+'.gz')
        else:copy(source,name)
    for source in sorted(args.run.glob('*.log')):copy(source,Path('logs')/source.name)
    for root,label in [(args.audit.parent,'review'),(args.run/'ot-reference-repeat','ot-reference-repeat')]:
        for source in sorted(root.rglob('*')):
            if source.is_file() and '__pycache__' not in source.parts:copy(source,Path(label)/source.relative_to(root))
    for name in ('independent-review.md','arithmetic-bounds.json'):
        if not (dest/'review'/name).exists():copy(args.run/'review'/name,Path('review')/name)
    if primary.path.parent != args.run:
        for source in sorted(primary.path.parent.glob('*.log')):copy(source,Path('chosen-logs')/source.name)
    old=read(args.run/'algorithm-regression/artifact.json')
    copy(Path(old['wasmPath']),'algorithm-artifact/original-gc-prepared.wasm')
    if args.ot_wasm:
        expected=read(args.run/'ot-reference-repeat/chosen-8/receipt.json')['wasm_sha256']
        need(sha(args.ot_wasm)==expected,'Different WASI OT reproduction module')
        compressed(args.ot_wasm,'ot-reference-repeat/reproduction.wasm.gz')
    binaries=[]
    current=read(args.native_receipt)
    binary=Path(current['binary'])
    need(sha(binary)==current['binary_sha256'],'Selected native reference binary changed')
    compressed(binary,'native/selected-reference-binary.gz')
    binaries.append({'role':'selected','declared_receipt_binary_path':str(binary),
        'binary_sha256':current['binary_sha256'],'stored':'native/selected-reference-binary.gz'})
    if comparison:
        receipt=args.run/'native-reference-receipt.json'
        original=read(receipt)
        preserved=args.run/'original-native-reference-binary.gz'
        need(hashlib.sha256(gzip.decompress(preserved.read_bytes())).hexdigest()==original['binary_sha256'],'Preserved initial native binary differs')
        copy(receipt,'initial-baseline/native-reference-receipt.json')
        copy(preserved,'native/original-reference-binary.gz')
        binaries.append({'role':'initial','declared_receipt_binary_path':original['binary'],
            'binary_sha256':original['binary_sha256'],'stored':'native/original-reference-binary.gz',
            'mapping':'Original absolute binary path was subsequently reused; preserved gzip bytes independently restore the original receipt hash.'})
    keep_bytes((json.dumps({'reference_json_sha256':sha(args.native),'binary_mappings':binaries},indent=2)+'\n').encode(),'native/binary-mappings.json')
    for name in ['maps.json','maps.svg','cost-summary.json']:copy(args.out/name,name)
    copy(Path(__file__),'report_private_los.py')
    save(dest/'file-index.json',{'schema':'private-los-curated-evidence-v1','raw_root':str(args.run.resolve()),
        'scope':'Exact compact source/data/independent models/prepared modules and representative captures. Full original trace/source archives stay at their recorded raw paths; complete indexes preserve every hash.',
        'files':index})


def main():
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--run',type=Path,default=Path('playground/private-los-20261031'))
    parser.add_argument('--primary',type=Path)
    parser.add_argument('--native',type=Path)
    parser.add_argument('--native-receipt',type=Path)
    parser.add_argument('--label',default='initial independent query workspaces')
    parser.add_argument('--comparison',type=Path,help='Complete matched initial fixture result directory')
    parser.add_argument('--comparison-audit',type=Path)
    parser.add_argument('--out',type=Path,required=True)
    parser.add_argument('--audit',type=Path)
    parser.add_argument('--counter',type=Path)
    parser.add_argument('--gc-baseline',type=Path,default=Path('playground/gc-20261031/round5-four-aes-001/selected-results/results.json'))
    parser.add_argument('--preview',action='store_true')
    parser.add_argument('--curate',type=Path)
    parser.add_argument('--report',type=Path,help='Explicit final report destination; requires --curate and full qualification')
    parser.add_argument('--ot-wasm',type=Path)
    args=parser.parse_args()
    if args.audit is None:args.audit=args.run/'review/actual-audit.json'
    if args.counter is None:args.counter=args.run/'counter-checks'
    primary=Run(args.primary or args.run/'selected-results',args.preview)
    if args.native is None:args.native=primary.path.parent/'native-reference.json'
    if args.native_receipt is None:args.native_receipt=primary.path.parent/'native-reference-receipt.json'
    comparison=Run(args.comparison) if args.comparison else None
    if comparison:
        need(primary.maps==comparison.maps,'Workspace comparison changed program/map contracts')
        need(primary.rows.keys()<=comparison.rows.keys() if args.preview else primary.rows.keys()==comparison.rows.keys(),'Workspace comparison changed populations')
        for key,row in primary.rows.items():
            need([s['reply']['checksums'] for s in row['samples']]==[s['reply']['checksums'] for s in comparison.rows[key]['samples']],'Workspace comparison changed output bytes')
    counter=Run(args.counter,structural=True) if (args.counter/'results.json').exists() else None
    if not args.preview:need(counter is not None,'Structural image not qualified')
    audit=verify_audit(args.audit,primary,counter,args.native) if args.audit.exists() and counter and primary.complete else None
    if not args.preview:need(audit is not None,'Independent actual-IC audit required')
    reg=regression(args.run/'algorithm-regression',args.gc_baseline)
    ot=ot_reference(args.run/'ot-reference-repeat')
    args.out.mkdir(parents=True,exist_ok=False)
    save(args.out/'maps.json',primary.maps)
    draw_maps(args.out/'maps.svg',primary.maps)
    costs=[{'program':p,'stage':s,'actual_n':n,'denominator':str(n),'status':r['status'],
            **{f:r[f] for f in FIELDS},'harness_cost':r['harness_cost'],'adjusted_cost':r['adjusted_cost'],
            'suite_id':r['suite_id'],'logical_ot_count':r['logical_ot_count'],
            **{f:r[f] for f in ('request_payload_bytes','reply_payload_bytes','request_framing_bytes','reply_framing_bytes')},
            'endpoint_wire_bytes':[{'request':a['endpoint_wire_request_bytes'],'reply':a['endpoint_wire_reply_bytes']} for a in r['samples']]}
           for (p,s,n),r in primary.rows.items()]
    save(args.out/'cost-summary.json',{'schema':'private-los-cost-summary-v1','status':'PREVIEW' if args.preview else 'PASS',
        'primary_artifact':primary.artifact,'counter_artifact':counter.artifact if counter else None,
        'counts':primary.counts,'inputs':{'primary_results_sha256':sha(primary.path/'results.json') if primary.complete else None,
        'audit_sha256':sha(args.audit) if audit else None,'native_reference_sha256':sha(args.native)},
        'costs':costs,'regression':reg,'ot_reference':ot,'selector_comparison':selector_comparison(primary),
        'comparison':{'artifact':comparison.artifact,'costs':[{
            'program':p,'stage':s,'actual_n':n,**{f:r[f] for f in FIELDS}} for (p,s,n),r in comparison.rows.items()]} if comparison else None})
    (args.out/'private-los-report.md').write_text(render(args,primary,counter,audit,reg,ot,comparison=comparison))
    if args.curate:
        need(not args.preview and audit,'Only fully qualified evidence may be curated')
        curate(args,primary,counter,comparison)
        (args.curate/'README.md').write_text(evidence_index(args,primary,counter,audit,comparison))
    if args.report:
        need(not args.preview and args.curate,'Final report requires fully qualified curation')
        args.report.parent.mkdir(parents=True,exist_ok=True)
        with args.report.open('x') as output:
            output.write(render(args,primary,counter,audit,reg,ot,args.report,comparison))
    print(json.dumps({'status':'PREVIEW' if args.preview else 'PASS','body_rows':len(costs),'out':str(args.out),'curated':str(args.curate) if args.curate else None}))

if __name__=='__main__':main()
