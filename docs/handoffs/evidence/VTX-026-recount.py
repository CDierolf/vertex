# The coordinator's recount (verify090.py), with one change for VTX-026's
# revision after 63a9aa2: the variants come from the environment, VARIANTS
# (by default the three it named), so that it counts B2R.
import sys, glob, os, collections
VARIANTS=tuple(os.environ.get('VARIANTS','b2s b2p b2q').split())
def load(path):
    rows={}
    for line in open(path, errors='replace'):
        if line.startswith('#') or ' | ' not in line: continue
        parts=line.rstrip('\n').split(' | ')
        key=tuple(parts[:4]); rows[key]=tuple(parts[4:])
    return rows
for d in sys.argv[1:]:
    tot=collections.Counter(); diff=collections.Counter(); status_only=collections.Counter(); missing=collections.Counter(); kept134=collections.Counter(); base134=0
    for bpath in sorted(glob.glob(d+'/*-base.txt')):
        if os.path.basename(bpath).startswith('log-'): continue
        env=os.path.basename(bpath)[:-9]
        base=load(bpath)
        for v in VARIANTS:
            other=load(d+'/'+env+'-'+v+'.txt')
            for k,r in base.items():
                if k not in other: missing[v]+=1; continue
                if r[0].split()[0] in ('134','abort','ABRT') or r[0].startswith('134'):
                    if v==VARIANTS[0]: base134+=1
                    if other[k][0].startswith('134'): kept134[v]+=1
                    continue
                tot[v]+=1
                if other[k]!=r: diff[v]+=1
                if other[k][0]!=r[0]: status_only[v]+=1
            missing[v+'-extra']+=len(set(other)-set(base))
    print(d, 'rows where base is not 134:',dict(tot),'| differ (whole row):',dict(diff),'| differ in status:',dict(status_only),'| missing:',dict(missing),'| base 134 rows:',base134,'kept 134:',dict(kept134))
