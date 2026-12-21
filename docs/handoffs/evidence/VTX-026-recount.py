# The coordinator's recount (verify090.py), with two changes for VTX-026:
# the variants come from the environment, VARIANTS (by default the three it
# named), so that it counts B2R; and it fails closed (R75-GPT-6, R75e-2): a
# malformed row, a duplicate key, a row present for one binary and missing for
# another, a file of an unexpected variant, an unexpected configuration, a
# binary's set of keys other than the run's matrix (environments x
# configurations x states x command lines, as try-090's and try-092's
# run-mx.sh, run-mx-release.sh and rv-matrix.sh define them), or a count of
# rows or configurations that is not the run's ends it with status 1 and a
# message, before anything is printed for that directory. The case directory
# that rv-case.sh writes into two command lines in place of @D is read as @D.
# A third change, for the implementing step (2026-12-18): VARIANTS=head
# counts the rows of VTX-026-mx-case.sh, thirteen fields, E66's nine and both
# streams whole, the digests of the files left and /dev/null; a row is then
# compared in all thirteen, as written, every binary having run under the
# same path. With VARIANTS=head every row must have thirteen fields; with
# any other VARIANTS nine, as before; any other count is a malformed row.
import sys, glob, os, collections, itertools, re
VARIANTS=tuple(os.environ.get('VARIANTS','b2s b2p b2q').split())
CONFIGS={'free','fcntlerr','getflerr','fcntlnosys','getflnosys','pollinval','pollnomem','pollerr','pollnosys','epollerr','sockerr','cloexecerr',
         'fcntlkill','getflkill','pollkill','epollkill','sockkill','cloexeckill','n1','n2','n3','n4','n5','excl'}
# Rows per binary and configurations, debug and release: E66 (B2R) as the
# reviewer agent of 8b72d9b counted them; E62 (B2S, B2P, B2Q) as E64 did.
EXPECT={('b2r',):((104760,24),(18360,17)), ('head',):((104760,24),(18360,17)), ('b2s','b2p','b2q'):((93960,22),(16200,15))}
# The matrix: debug runs (run-mx.sh) and release runs (run-mx-release.sh).
F16='free epollerr epollkill fcntlerr fcntlkill getflerr getflkill fcntlnosys getflnosys pollinval pollerr pollkill pollnomem pollnosys sockerr sockkill'.split()
R15='free fcntlkill getflkill fcntlerr getflerr fcntlnosys getflnosys pollinval pollerr pollkill epollerr epollkill n1 n3 n4'.split()
CLOEXEC=['cloexecerr','cloexeckill']; LIMITS='n1 n2 n3 n4 n5'.split()
def debug_envs(f):
    e={'dev':f+LIMITS+['excl'],'absent':f+LIMITS,'fifo':f+['excl'],'prog':f+['excl'],'regular':f+['excl']}
    e.update({n:f for n in ('dir','dangling','nodevmount','mode000','ro')}); return e
MATRIX={('b2r',):(debug_envs(F16+CLOEXEC),{'dev':R15+CLOEXEC,'absent':R15+CLOEXEC}),
        ('head',):(debug_envs(F16+CLOEXEC),{'dev':R15+CLOEXEC,'absent':R15+CLOEXEC}),
        ('b2s','b2p','b2q'):(debug_envs(F16),{'dev':R15,'absent':R15})}
STATES=[''.join(t) for t in itertools.product('ucp',repeat=3)]
CMDS=['check ok.vtx','check bad.vtx','check missing.vtx','build ok.vtx -o out','--help','-h','frob','','check /dev/stdin','check /dev/stdout',
      'check /dev/stderr','check l2','build ok.vtx -o l1','build ok.vtx -o l2','build bad.vtx -o l2','build missing.vtx -o l2',
      'check /proc/self/fd/0@D/ok.vtx','build ok.vtx -o /proc/self/fd/1@D/x1','build ok.vtx -o l0','build /dev/stdin -o out']
def matrix_keys(env, configs): return {(env,c,s,m) for c in configs for s in STATES for m in CMDS}
def fail(msg): sys.exit('recount: FAIL: '+msg)
def check_keys(path, keys, want):
    if keys!=want:
        extra=sorted(keys-want); lost=sorted(want-keys)
        fail(f'{path}: {len(extra)} rows not in the matrix{" (first "+str(extra[0])+")" if extra else ""}, {len(lost)} of the matrix missing{" (first "+str(lost[0])+")" if lost else ""}')
FIELDS=13 if VARIANTS==('head',) else 9
def load(path, env):
    rows={}
    for n,line in enumerate(open(path, errors='replace'),1):
        if line.startswith('#'): continue
        parts=line.rstrip('\n').split(' | ')
        if len(parts)!=FIELDS or parts[0]!=env or not parts[4]: fail(f'malformed row {path}:{n}')
        if parts[1] not in CONFIGS: fail(f'unexpected configuration {parts[1]!r} {path}:{n}')
        key=(parts[0],parts[1],parts[2],re.sub(r'(/proc/self/fd/[0-9])/\S+/priv/c[0-9]+/',r'\1@D/',parts[3]))
        if key in rows: fail(f'duplicate key {key} {path}:{n}')
        rows[key]=tuple(parts[4:])
    return rows
if VARIANTS not in EXPECT: fail(f'no expected coverage for VARIANTS={" ".join(VARIANTS)}')
for d in sys.argv[1:]:
    tot=collections.Counter(); diff=collections.Counter(); status_only=collections.Counter(); missing=collections.Counter(); kept134=collections.Counter(); base134=0
    nrows=0; configs=set()
    envs=MATRIX[VARIANTS][d.rstrip('/').endswith('-release')]
    found={os.path.basename(b)[:-9] for b in glob.glob(d+'/*-base.txt') if not os.path.basename(b).startswith('log-')}
    if found!=set(envs): fail(f'{d}: environments {sorted(found)}, expected {sorted(envs)}')
    for bpath in sorted(glob.glob(d+'/*-base.txt')):
        if os.path.basename(bpath).startswith('log-'): continue
        env=os.path.basename(bpath)[:-9]
        want=matrix_keys(env, envs[env])
        for f in glob.glob(d+'/'+env+'-*.txt'):
            if f[len(d)+len(env)+2:-4] not in ('base',)+VARIANTS: fail(f'unexpected variant {f}')
        base=load(bpath, env)
        check_keys(bpath, set(base), want)
        nrows+=len(base); configs|={k[1] for k in base}
        for v in VARIANTS:
            if not os.path.exists(d+'/'+env+'-'+v+'.txt'): fail(f'no rows of {v} for {env} in {d}')
            other=load(d+'/'+env+'-'+v+'.txt', env)
            check_keys(d+'/'+env+'-'+v+'.txt', set(other), want)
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
