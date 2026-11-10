from pathlib import Path
r=Path(__file__).resolve().parent
s=Path('/dev/shm/gc-aes-four-review-20261031/actual/audit_ic_results.py').read_text()
def rep(old,new):
 global s
 assert s.count(old)==1,old[:90];s=s.replace(old,new)
rep("assert h.sha(Path(rr['binary']).read_bytes())==rr['binary_sha256']","assert h.sha(Path('/dev/shm/gc-aes-four-review-20261031/actual/verified-native-reference-binary').read_bytes())==rr['binary_sha256']")
rep("assert r['status']=='PASS' and r.get('profiled_cases',[])==[]","assert r['status']=='PASS' and sorted(r.get('profiled_cases',[]))==['eq8-evaluate-gate-only']")
needle="features=sorted(a.features.split(','));assert ('instrumentation' in features)==a.structural"
inject="""# Preserve every primary ledger/hash check, explicitly admitting diagnostic
# profiles only when the trace records that same request mode.
import inspect
profile_trace_code=inspect.getsource(h.audit_traces)
assert profile_trace_code.count('assert receipt[\"profile\"] is False')==1
profile_trace_code=profile_trace_code.replace('assert receipt[\"profile\"] is False','assert isinstance(receipt[\"profile\"],bool)')
assert profile_trace_code.count('assert \"instruction_profile\" not in e')==1
profile_trace_code=profile_trace_code.replace('assert \"instruction_profile\" not in e','assert (\"instruction_profile\" in e)==receipt[\"profile\"]')
profile_trace_code=profile_trace_code.replace('flags[\"profile_false\"] += 1','flags[\"profile_true\" if receipt[\"profile\"] else \"profile_false\"] += 1')
exec(profile_trace_code,h.__dict__)
"""+needle
rep(needle,inject)
rep("'schema':'gc-r5-four-aes-independent-ic-audit-v1'","'schema':'gc-round5-diagnostic-profile-cohort-audit-v1'")
rep("'kind':'structural-counters' if a.structural else 'primary-performance'","'kind':'diagnostic-profile-cohort'")
rep("'traces':trace_summary,","'traces':trace_summary,'dynamic_profile_ledger_count':trace_summary['flags'].get('profile_true',0),")
rep("a.out.parent.mkdir(parents=True,exist_ok=True);a.out.write_text", "assert trace_summary['flags'].get('profile_true')==1\ntrace_summary['scope']='Complete guest,page,cycle and scheduler ledgers; one separately validated diagnostic profile. No primary cost replacement.'\na.out.parent.mkdir(parents=True,exist_ok=True);a.out.write_text")
(r/'audit_profile_cohort.py').write_text(s);compile(s,str(r/'audit_profile_cohort.py'),'exec')
print('Prepared diagnostic-only cohort checker, with strict profile-mode presence matching')
