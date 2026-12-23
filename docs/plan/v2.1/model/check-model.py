"""Independent arithmetic checks for the included JS output. Standard library, Python 3.10+."""
from pathlib import Path
from math import comb,isclose,ceil
from decimal import Decimal as D
import json
data=json.loads(Path(__file__).with_name('scenarios.json').read_text())
count=0
def check(ok):
    global count
    if not ok: raise AssertionError('failure at check '+str(count+1))
    count+=1
def eq(x,y):check(isclose(float(x),float(y),rel_tol=1e-10,abs_tol=1e-10))
for key,case in data['cases'].items():
    raw=case['inputs']
    a={k:D(str(v)) for k,v in raw.items()}
    check(len(case['options'])==(a['gpus']+1)*(a['cpus']+1)+a['trusted'])
    times=[]; singles=[]; homes=[]; pools=[]
    for x in case['options']:
        c,g=x['c'],x['g']
        local=(c+g==0)
        workers=1 if local else c
        direct=x['kind']=='trusted'
        missing=max(0,a['cold']-(a['gpus']-g))
        path=0 if local else ((a['bytesRow']+a['extraBytesRow'])*a['rows']+missing*a['modelMB']*10**6)*8/a['mbps']/10**6
        runtime=a['rows']/(workers*a['cpuRate']+g*a['gpuRate'])
        if not local:runtime*=100/(100-a['waste'])
        q=ceil(a['sample']*a['rows']/100)/a['checkRate']
        if direct:q=0;runtime=a['rows']/a['checkRate']
        time=runtime+path+q+(0 if local else a['queue']+a['setup'])
        wh=((workers*a['cpuW']+g*a['gpuW'])*runtime+q*a['checkW']+(0 if local else time*a['clientW']))/3600
        if direct:wh=runtime*a['checkW']/3600
        fee=0 if local else (c*a['cpuCHF']+g*a['gpuCHF'])*runtime/3600+path*a['mbps']/8000*a['gbCHF']
        for k,v in dict(wire=path,work=runtime,audit=q,total=time,energy=wh,electricity=wh*a['price']/1000,fee=fee).items():eq(x[k],v)
        ok=path*a['mbps']*1000000/8<=a['remainingMiB']*1048576
        check(x['eligible']==ok)
        if not ok:continue
        times.append(time)
        if local:homes.append(time)
        if c+g>1:pools.append(time)
        if c+g<=1: singles.append(time)
    eq(case['fastest']['total'],min(times));eq(case['single']['total'],min(singles))
    if a['sample']==100:
        if a['trusted']:eq(case['best']['total'],a['rows']/a['checkRate'])
        else:check(case['best'] is None)
    else:
        take=min(homes)
        if 100*(take-min(singles))>=a['margin']*take:take=min(singles)
        if pools and 100*(min(singles)-min(pools))>=a['margin']*min(singles):take=min(pools)
        eq(case['best']['total'],take)
for f in data['fleet']:
    n=f['n']
    eq(f['compute'],n*0.04608);eq(f['limit'],min(n*0.04608,180,36))
    if n<=1000:
        # Condition on the total count of ready devices. Each has exactly one role.
        shape=any5=0.
        for k in range(5,n+1):
            prob=comb(n,k)*.05**k*.95**(n-k)
            mixed=1-sum(comb(k,j)*.2**j*.8**(k-j) for j in range(4))-.2**k
            shape+=prob*mixed;any5+=prob
        eq(f['any'],any5);eq(f['shaped'],shape);eq(f['shared'],.9*shape)
for d in data['detection']:
    eq(d['p'],1-comb(100000-d['bad'],2000)/comb(100000,2000))
cases=data['cases']
eq(cases['legacy']['pool']['total'],30+1e5/340)
check((cases['coldCap']['best']['c'],cases['coldCap']['best']['g'])==(1,2))
check(cases['tiny']['best']['local'])
check(cases['smallPilot']['single']['total']/cases['smallPilot']['pool']['total']<1.5)
check(cases['waste40']['pool']['energy']>cases['waste40']['local']['energy'])
print(f'{count} arithmetic checks passed across {len(cases)} placement cases, {len(data["fleet"])} fleet sizes and {len(data["detection"])} detection cases.')
print('Scope: deterministic model output only. No pilot, network or hardware measurements.')
