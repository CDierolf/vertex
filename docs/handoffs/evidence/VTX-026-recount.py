# The coordinator's recount (verify090.py), with two changes for VTX-026:
# the variants come from the environment, VARIANTS (by default the three it
# named), so that it counts B2R; and it fails closed (R75-GPT-6): a malformed
# row, a duplicate key, a row present for one binary and missing for another,
# a file of an unexpected variant, an unexpected configuration, or a count of
# rows or configurations that is not the run's ends it with status 1 and a
# message, before anything is printed for that directory.
import sys, glob, os, collections
VARIANTS=tuple(os.environ.get('VARIANTS','b2s b2p b2q').split())
CONFIGS={'free','fcntlerr','getflerr','fcntlnosys','getflnosys','pollinval','pollnomem','pollerr','pollnosys','epollerr','sockerr','cloexecerr',
         'fcntlkill','getflkill','pollkill','epollkill','sockkill','cloexeckill','n1','n2','n3','n4','n5','excl'}
# Rows per binary and configurations, debug and release: E66 (B2R) as the
# reviewer agent of 8b72d9b counted them; E62 (B2S, B2P, B2Q) as E64 did.
EXPECT={('b2r',):((104760,24),(18360,17)), ('b2s','b2p','b2q'):((93960,22),(16200,15))}
def fail(msg): sys.exit('recount: FAIL: '+msg)
def load(path, env):
    rows={}
    for n,line in enumerate(open(path, errors='replace'),1):
        if line.startswith('#'): continue
        parts=line.rstrip('\n').split(' | ')
        if len(parts)!=9 or parts[0]!=env or not parts[4]: fail(f'malformed row {path}:{n}')
        if parts[1] not in CONFIGS: fail(f'unexpected configuration {parts[1]!r} {path}:{n}')
        key=tuple(parts[:4])
        if key in rows: fail(f'duplicate key {key} {path}:{n}')
        rows[key]=tuple(parts[4:])
    return rows
if VARIANTS not in EXPECT: fail(f'no expected coverage for VARIANTS={" ".join(VARIANTS)}')
for d in sys.argv[1:]:
    tot=collections.Counter(); diff=collections.Counter(); status_only=collections.Counter(); missing=collections.Counter(); kept134=collections.Counter(); base134=0
    nrows=0; configs=set()
    for bpath in sorted(glob.glob(d+'/*-base.txt')):
        if os.path.basename(bpath).startswith('log-'): continue
        env=os.path.basename(bpath)[:-9]
        for f in glob.glob(d+'/'+env+'-*.txt'):
            if f[len(d)+len(env)+2:-4] not in ('base',)+VARIANTS: fail(f'unexpected variant {f}')
        base=load(bpath, env)
        nrows+=len(base); configs|={k[1] for k in base}
        for v in VARIANTS:
            if not os.path.exists(d+'/'+env+'-'+v+'.txt'): fail(f'no rows of {v} for {env} in {d}')
            other=load(d+'/'+env+'-'+v+'.txt', env)
            if set(other)!=set(base): fail(f'{env}: {len(set(base)-set(other))} rows of base missing for {v}, {len(set(other)-set(base))} of {v} missing for base')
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
    want=EXPECT[VARIANTS][d.rstrip('/').endswith('-release')]
    if (nrows,len(configs))!=want: fail(f'{d}: {nrows} rows over {len(configs)} configurations a binary, expected {want[0]} over {want[1]}')
    print(d, 'rows where base is not 134:',dict(tot),'| differ (whole row):',dict(diff),'| differ in status:',dict(status_only),'| missing:',dict(missing),'| base 134 rows:',base134,'kept 134:',dict(kept134))
