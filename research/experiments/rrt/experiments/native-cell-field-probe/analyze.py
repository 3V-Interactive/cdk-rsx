#!/usr/bin/env python3
"""Summarize changed native fields; emitted bytes are diagnostic, not timing."""
import argparse
from collections import Counter, defaultdict
import json
from pathlib import Path

parser=argparse.ArgumentParser(description=__doc__)
parser.add_argument('traces',nargs='+',type=Path)
parser.add_argument('--output',type=Path,required=True)
args=parser.parse_args()
groups=defaultdict(list)
for path in args.traces:
    records={}
    for line in path.read_text().splitlines():
        row=line.split('\t')
        if row[0]=='S':
            _,case,sequence,name,size,same=row
            kind='Node' if '::v1::Node<' in name else 'Execution'
            record={'bytes':int(size),'same_reference_proof':same=='true','fields':[]}
            assert sequence not in records
            records[sequence]=record
            groups[(case,kind)].append(record)
        elif row[0]=='F':
            _,sequence,name,size,changed,free,same,old,new=row
            records[sequence]['fields'].append({'path':name,'bytes':int(size),'changed_bytes':int(changed),'reference_free':free=='true','same_references':same=='true','old_occurrences':int(old),'new_occurrences':int(new)})
        elif row:
            raise ValueError(line)

result={}
print('case,kind,sets,scalar_only,no_reference_delta,whole_bytes,changed_leaf_bytes,changed_top_field_bytes,changed_bytes')
for (case,kind),records in groups.items():
    widths={}
    for record in records:
        for field in record['fields']:
            if field['path'].count('.')==1:
                widths[field['path']]=field['bytes']
    top_bytes=0
    for record in records:
        names={'.'+field['path'].split('.')[1] for field in record['fields']}
        for name in names:
            assert name in widths,(case,kind,name)
            top_bytes+=widths[name]
    masks=Counter(','.join(field['path'] for field in record['fields']) for record in records)
    fields=defaultdict(lambda:{'sets':0,'slot_bytes':0,'changed_bytes':0,'reference_delta_sets':0})
    for record in records:
        assert sum(field['bytes'] for field in record['fields'])<=record['bytes']
        for field in record['fields']:
            entry=fields[field['path']]
            entry['sets']+=1
            entry['slot_bytes']+=field['bytes']
            entry['changed_bytes']+=field['changed_bytes']
            entry['reference_delta_sets']+=not field['same_references']
    summary={
        'sets':len(records),
        'no_change_sets':sum(not record['fields'] for record in records),
        'scalar_only_sets':sum(bool(record['fields']) and all(f['reference_free'] for f in record['fields']) for record in records),
        'same_reference_proof_sets':sum(record['same_reference_proof'] for record in records),
        'no_reference_delta_sets':sum(all(f['same_references'] for f in record['fields']) for record in records),
        'whole_slot_bytes':sum(record['bytes'] for record in records),
        'changed_leaf_slot_bytes':sum(f['bytes'] for record in records for f in record['fields']),
        'changed_top_field_slot_bytes':top_bytes,
        'changed_canonical_bytes':sum(f['changed_bytes'] for record in records for f in record['fields']),
        'field_widths':widths,
        'patterns':dict(masks.most_common()),
        'fields':dict(fields),
    }
    result[f'{case}:{kind}']=summary
    print(','.join(map(str,[case,kind,summary['sets'],summary['scalar_only_sets'],summary['no_reference_delta_sets'],summary['whole_slot_bytes'],summary['changed_leaf_slot_bytes'],summary['changed_top_field_slot_bytes'],summary['changed_canonical_bytes']])))
args.output.write_text(json.dumps(result,indent=2,sort_keys=True)+'\n')
