import argparse,pathlib,json,hashlib,csv
from fractions import Fraction
p=argparse.ArgumentParser();p.add_argument('baseline');p.add_argument('candidate');p.add_argument('--out',required=True);a=p.parse_args();bp=pathlib.Path(a.baseline);cp=pathlib.Path(a.candidate);b=json.loads(bp.read_text());c=json.loads(cp.read_text());out=pathlib.Path(a.out);out.mkdir()
assert b['status']==c['status']=='PASS'
for key in ['host','config','count','boundaries','accuracy']:assert b[key]==c[key],key
assert b['artifact']['interfaceSha256']==c['artifact']['interfaceSha256'];assert b['session']['binarySha256']==c['session']['binarySha256'];assert len(b['rows'])==len(c['rows'])
assert [(x['name'],x['status'])for x in b['lifecycle']]==[(x['name'],x['status'])for x in c['lifecycle']]
def mean(s):return Fraction(int(s['total']),s['samples'])
def delta(x,y):return {'before':str(x),'after':str(y),'delta':str(y-x),'percent':float((y/x-1)*100)if x else None}
rows=[]
for x,y in zip(b['rows'],c['rows']):
 for key in ['label','samples','inputs','replies','replyDigest']:assert x[key]==y[key],(x['label'],key)
 rows.append({'label':x['label'],'samples':x['samples'],'instructions':delta(mean(x['instructions']),mean(y['instructions'])),'pageFees':delta(mean(x['pageFees']),mean(y['pageFees'])),'nonPageRemainder':delta(mean(x['instructions'])-mean(x['pageFees']),mean(y['instructions'])-mean(y['pageFees'])),'latencyMillisBefore':x['latencyMillis'],'latencyMillisAfter':y['latencyMillis']})
ordinary={}
for label,predicate in [('all-admissions',lambda x:'submit-'in x['label']),('ordinary-admissions',lambda x:x['label'].startswith('ordinary-submit-'))]:
 xb=[x for x in b['rows']if predicate(x)];yc=[x for x in c['rows']if predicate(x)];count=sum(x['samples']for x in xb);ordinary[label]={'calls':count,'instructions':delta(Fraction(sum(int(x['instructions']['total'])for x in xb),count),Fraction(sum(int(x['instructions']['total'])for x in yc),count)),'pageFees':delta(Fraction(sum(int(x['pageFees']['total'])for x in xb),count),Fraction(sum(int(x['pageFees']['total'])for x in yc),count))}
result={'status':'PASS','baseline':{'path':str(bp),'sha256':hashlib.sha256(bp.read_bytes()).hexdigest(),'artifact':b['artifact']},'candidate':{'path':str(cp),'sha256':hashlib.sha256(cp.read_bytes()).hexdigest(),'artifact':c['artifact']},'scope':'Same fixed real2304report stream, typed API, host bytes, physical calls and exact business/oracle outputs. Complete costs include page fees; boundary rows have one physical sample, ordinary cohorts retain explicit denominators. Non-page remainder is arithmetic diagnostics, not isolated business body cost.','aggregates':ordinary,'rows':rows,'capacity':{'before':b['afterReports']['status']['memory_metrics'],'after':c['afterReports']['status']['memory_metrics']}}
(out/'comparison.json').write_text(json.dumps(result,indent=2)+'\n')
with(out/'comparison.csv').open('w')as f:
 w=csv.writer(f);w.writerow(['label','samples','before_instructions','after_instructions','cost_delta_percent','before_page_fees','after_page_fees','non_page_delta'])
 for r in rows:w.writerow([r['label'],r['samples'],r['instructions']['before'],r['instructions']['after'],r['instructions']['percent'],r['pageFees']['before'],r['pageFees']['after'],r['nonPageRemainder']['delta']])
print(json.dumps({'status':'PASS','rows':len(rows),'aggregates':ordinary},indent=2))
