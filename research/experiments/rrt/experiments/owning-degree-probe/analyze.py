#!/usr/bin/env python3
"""Validate native diagnostic events and summarize distinct targets/aliases."""
import argparse
import collections
import json
from pathlib import Path

def analyze(path):
    cases = []
    case = None
    for line in Path(path).read_text().splitlines():
        if not line.startswith("graph\t"):
            continue
        _, event, *v = line.split("\t")
        if event == "case":
            case = dict(name=v[0], sources={}, allocations={}, live_graph={}, graph_allocs=[], checkpoints=[], writes=0, write_bytes=0, stores=[])
            cases.append(case)
            continue
        assert case is not None
        def source(key):
            assert key in case['sources'], (event, key)
            return case['sources'][key]
        if event == "descriptor":
            store, serial, slot, state, kind, schema, rank, degree = v
            key = (store, int(serial)); state = int(state)
            if key not in case['sources']:
                assert state == 1, (event, key, state)
                case['sources'][key] = dict(store=store, serial=int(serial), slot=int(slot), kind=int(kind), schema=int(schema), rank=int(rank), type='', state=state, descriptor_degree=int(degree), edges={}, max_degree=0, max_committed_degree=0, max_alias=0, all_ranked=True, targets=set(), background=not bool(case['checkpoints']), alias_increments=0, leaf_allocs=0, branch_allocs=0, graph_extent=0, graph_payload=0)
                if store not in case['stores']: case['stores'].append(store)
            r = source(key); r['state']=state; r['descriptor_degree']=int(degree)
        elif event == "type":
            store, serial, label = v
            source((store,int(serial)))['type'] = label
        elif event == "allocate":
            store, serial, offset, incarnation, payload, extent = v
            key = (store,int(offset),int(incarnation))
            if store == '0' * 32:
                # Shared-metadata allocations use ResourceId::default(), so
                # independent Stores have no resource namespace here. They are
                # counted by event ordinal and cannot be ownership graph nodes.
                key += (len(case['allocations']),)
            assert key not in case['allocations']
            case['allocations'][key] = dict(source=(store,int(serial)), payload=int(payload), extent=int(extent))
        elif event == "graph_allocate":
            store, serial, offset, incarnation, role = v
            key = (store,int(offset),int(incarnation)); a=case['allocations'][key]
            assert a['source'] == (store,int(serial))
            assert a['payload'] == (64 if role=='leaf' else 48)
            assert a['extent'] == 256
            case['live_graph'][key]=a
            case['graph_allocs'].append(a | {'role':role})
            r=source(a['source']);r[role+'_allocs']+=1;r['graph_extent']+=a['extent'];r['graph_payload']+=a['payload']
        elif event == "edge":
            store, serial, target, count=v; key=(store,int(serial));target=(store,int(target));count=int(count)
            r=source(key); t=source(target); old=r['edges'].get(target,0)
            assert count>0
            r['edges'][target]=count;r['targets'].add(target)
            r['max_degree']=max(r['max_degree'],len(r['edges']))
            r['max_alias']=max(r['max_alias'],count)
            r['all_ranked'] &= t['rank']>=0
            if old: r['alias_increments']+=max(0,count-old)
        elif event == "remove":
            store, serial, target=v
            source((store,int(serial)))['edges'].pop((store,int(target)))
        elif event == "free":
            store, serial, offset, incarnation=v
            case['live_graph'].pop((store,int(offset),int(incarnation)),None)
        elif event == "graph_write":
            store, serial, offset, incarnation, size=v
            key=(store,int(offset),int(incarnation))
            assert key in case['live_graph'], (event,key)
            case['writes']+=1;case['write_bytes']+=int(size)
        elif event == "checkpoint":
            label, active, retired, blocks, allocated, backing=v
            by_degree=[0,0,0];single_ranked=aliases=0;live_count=collections.Counter()
            live_bytes=0
            for key,r in case['sources'].items():
                assert len(r['edges'])==r['descriptor_degree'], (label,key,r)
                if r['state']:
                    n=len(r['edges']);by_degree[min(n,2)]+=1
                    live_count[(r['store'],r['state'])]+=1
                    r['max_committed_degree']=max(r['max_committed_degree'],n)
                    if n==1 and source(next(iter(r['edges'])))['rank']>=0:single_ranked+=1
                    aliases+=sum(max(0,c-1) for c in r['edges'].values())
                    actual=sum(1 for a in case['live_graph'].values() if a['source']==key)
                    assert actual==(2*n-1 if n else 0),(label,key,n,actual)
            # Two-peer checkpoints report one Store each; source order is explicit in fixture.
            store=case['stores'][1 if label.startswith('b-') else 0]
            assert live_count[(store,1)]==int(active),(label,'active',live_count,active)
            assert live_count[(store,2)]==int(retired),(label,'retired',live_count,retired)
            live_bytes=sum(a['extent'] for a in case['live_graph'].values())
            case['checkpoints'].append(dict(label=label,active=int(active),retired=int(retired),allocated_blocks=int(blocks),allocated_bytes=int(allocated),backing_bytes=int(backing),global_sources_degree_0_1_2plus=by_degree,global_alias_excess=aliases,global_single_ranked_sources=single_ranked,global_graph_extent_bytes=live_bytes,cumulative_graph_extent_bytes=sum(a['extent'] for a in case['graph_allocs'])))
        else:
            raise AssertionError(event)
    results=[]
    for c in cases:
        sources=list(c['sources'].values());allocs=c['graph_allocs']
        totals=dict(sources=len(sources),all_allocations=len(c['allocations']),all_extent_bytes=sum(a['extent'] for a in c['allocations'].values()),graph_leaf_allocations=sum(r['leaf_allocs'] for r in sources),graph_branch_allocations=sum(r['branch_allocs'] for r in sources),graph_extent_bytes=sum(a['extent'] for a in allocs),graph_payload_bytes=sum(a['payload'] for a in allocs),graph_publish_writes=c['writes'],graph_publish_bytes=c['write_bytes'],checkpoints=len(c['checkpoints']))
        rows=[]
        for scope,rs in [('all',sources),('work',[r for r in sources if not r['background']])]:
            hist=[sum(r['max_degree']==0 for r in rs),sum(r['max_degree']==1 for r in rs),sum(r['max_degree']>=2 for r in rs)]
            eligible=[r for r in rs if r['max_degree']==1 and r['all_ranked']]
            rows.append(dict(scope=scope,sources=len(rs),lifetime_max_degree_0_1_2plus=hist,committed_max_degree_0_1_2plus=[sum(r['max_committed_degree']==0 for r in rs),sum(r['max_committed_degree']==1 for r in rs),sum(r['max_committed_degree']>=2 for r in rs)],transient_only_multi_sources=sum(r['max_degree']>=2 and r['max_committed_degree']<=1 for r in rs),sources_with_repeated_aliases=sum(r['max_alias']>1 for r in rs),max_alias=max([r['max_alias'] for r in rs],default=0),alias_increments=sum(r['alias_increments'] for r in rs),strict_single_ranked_sources=len(eligible),strict_single_ranked_leaf_allocations=sum(r['leaf_allocs'] for r in eligible),strict_single_ranked_extent_bytes=sum(r['graph_extent'] for r in eligible)))
        grouped=collections.defaultdict(list)
        for r in sources:grouped[r['type'] or f"kind:{r['kind']:08x}"].append(r)
        groups=[]
        for label,rs in sorted(grouped.items()):
            eligible=[r for r in rs if r['max_degree']==1 and r['all_ranked']]
            groups.append(dict(type=label,sources=len(rs),lifetime_max_degree_0_1_2plus=[sum(r['max_degree']==0 for r in rs),sum(r['max_degree']==1 for r in rs),sum(r['max_degree']>=2 for r in rs)],transient_only_multi=sum(r['max_degree']>=2 and r['max_committed_degree']<=1 for r in rs),max_alias=max(r['max_alias'] for r in rs),leaf_allocs=sum(r['leaf_allocs'] for r in rs),branch_allocs=sum(r['branch_allocs'] for r in rs),strict_single_ranked_leaf_allocs=sum(r['leaf_allocs'] for r in eligible)))
        results.append(dict(case=c['name'],totals=totals,scopes=rows,types=groups,checkpoints=c['checkpoints']))
    return results

if __name__=='__main__':
    parser=argparse.ArgumentParser();parser.add_argument('logs',nargs='+');parser.add_argument('--output',required=True);args=parser.parse_args()
    result=[]
    for path in args.logs: result.extend(analyze(path))
    Path(args.output).write_text(json.dumps(result,indent=2)+'\n')
    for r in result:
        scope=r['scopes'][0];t=r['totals'];eligible=scope['strict_single_ranked_extent_bytes']
        print(r['case'],'degree',scope['lifetime_max_degree_0_1_2plus'],'transient',scope['transient_only_multi_sources'],'alias',scope['sources_with_repeated_aliases'],'graph',t['graph_extent_bytes'],'strict_single',eligible,f"{eligible/t['graph_extent_bytes']:.1%}" if t['graph_extent_bytes'] else '')
