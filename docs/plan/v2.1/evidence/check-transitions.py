"""Bounded safety exploration, one result and two workers. No real timers or live agent."""
from dataclasses import dataclass,replace as r
from collections import deque
@dataclass(frozen=True)
class State:
    job:str='OPEN'
    phase:str='READY'
    generation:int=0             # attempt 1 maps to worker A, attempt 2 to worker B
    claimed:int=0                 # per-worker bit masks
    running:int=0
    boot:int=0
    grant_boot:int=0
    connected:int=3
    pinned:bool=False
    audit:bool=False
    published:int=0
    releases:int=0
    holds:int=0
    spent:int=0
def close(s,job):
    return r(s,job=job,spent=s.spent+s.holds,holds=0)
def retire(s,cause):
    retry=s.generation<2
    return r(s,job='OPEN' if retry else 'FAILED',phase='READY' if retry else cause,
             spent=s.spent+s.holds,holds=0)
def step(s,e):
    # Local effects precede authority checks, even after cancellation or replacement.
    if ':' in e:
        op,idx=e.split(':');i=int(idx);mask=1<<(i-1)
        if op=='link':return r(s,connected=s.connected^mask)
        if op=='boot' and not s.boot&mask:return r(s,boot=s.boot|mask,running=s.running&~mask)
        if op=='stop':return r(s,running=s.running&~mask)
        if op=='lease_end':
            z=r(s,running=s.running&~mask)
            if i==s.generation and s.phase=='LEASED' and s.job=='OPEN':return retire(z,'EXPIRED')
            return z
    if s.job!='OPEN':return s
    if e=='cancel':return close(s,'CANCELLED')
    if e=='restore_uncertain':return close(s,'UNKNOWN')
    if e=='grant' and s.phase=='READY' and s.generation<2:
        bit=1<<s.generation
        if s.connected&bit and not s.running&bit:
            return r(s,phase='LEASED',generation=s.generation+1,grant_boot=s.boot&bit,holds=1)
    if e=='audit_end' and s.phase=='STAGED':return close(s,'FAILED')
    if e=='loss' and s.pinned:return r(s,pinned=False)
    if ':' not in e or i!=s.generation:return s
    if op=='fence' and s.phase=='LEASED':
        # Local computation can outlive its durable right. Retain full maximum as spent.
        return retire(s,'REVOKED')
    if not s.connected&mask:return s
    if op=='claim' and s.phase=='LEASED' and s.boot&mask==s.grant_boot and not s.claimed&mask:
        return r(s,running=s.running|mask,claimed=s.claimed|mask)
    if op=='fail' and s.phase=='LEASED':
        return retire(r(s,running=s.running&~mask),'FAILED')
    if op=='stage' and s.phase=='LEASED' and s.running&mask and s.grant_boot==s.boot&mask:
        return r(s,phase='STAGED',running=s.running&~mask,pinned=True)
    if op=='verify' and s.phase=='STAGED' and s.pinned:return r(s,audit=True)
    if op=='commit' and s.phase=='STAGED' and s.audit and s.pinned:
        return r(close(s,'PUBLISHED'),published=s.published+1,releases=s.releases+1)
    return s
def require(b,msg):
    if not b:raise AssertionError(msg)
events=['cancel','grant','audit_end','loss','restore_uncertain']
events+=[f'{v}:{n}' for n in (1,2) for v in ('link','boot','stop','lease_end','claim','stage','verify','commit','fence','fail')]
start=State()
q=deque([start]);seen={start};edges=0;overlaps=0;cancelled_running=0
while q:
    s=q.popleft()
    if s.running==3:overlaps+=1
    if s.job=='CANCELLED' and s.running:cancelled_running+=1
    for i in (1,2):
        mask=1<<(i-1)
        if s.running&mask:
            require(not step(s,f'lease_end:{i}').running&mask,('local expiry ignored',s))
    for e in events:
        a=step(s,e);edges+=1
        require(a.published==a.releases<=1,(s,e))
        require(a.holds+a.spent==a.generation<=2,(s,e))
        require(not (a.running&~a.claimed),(s,e))
        if s.job!='OPEN':require(s.job==a.job and s.published==a.published and not a.running&~s.running,(s,e))
        if a.published:require(a.audit and a.pinned and not a.running&(1<<(a.generation-1)) and a.job=='PUBLISHED',(s,e))
        if a.running&~s.running:require(a.claimed!=s.claimed and a.boot&(1<<(a.generation-1))==a.grant_boot,(s,e))
        if s.generation==2 and e in ['stage:1','verify:1','commit:1','fail:1','claim:1']:require(a==s,(s,e))
        if a not in seen:seen.add(a);q.append(a)
def run(*seq):
    s=start
    for e in seq:s=step(s,e)
    return s
base=('grant','claim:1','stage:1')
race=('grant','claim:1','link:1','fence:1','grant','claim:2','link:1')
won=race+('stage:1','verify:1','commit:1','stage:2','verify:2','commit:2')
require(run(*base,'lease_end:1','boot:1','verify:1','commit:1').published==1,'durable stage')
require(run(*base,'verify:1','loss','commit:1').published==0,'missing pin')
require(run(*base,'verify:1','cancel','commit:1').job=='CANCELLED','cancel wins')
require(run(*base,'verify:1','commit:1','cancel','commit:1').published==1,'accept wins')
require(run('grant','boot:1','claim:1').claimed==0,'stale boot')
require(run('grant','claim:1','stop:1','claim:1').running==0,'same ID cannot relaunch')
require(run(*base,'verify:1','audit_end','commit:1').published==0,'audit timeout')
require(run('grant','claim:1','link:1','cancel','lease_end:1').running==0,'expiry after cancel')
require(run(*race).running==3,'old physical work overlaps with replacement')
require(run(*won).published==1 and run(*won).running==1,'only replacement publishes')
require(run(*won,'lease_end:1').running==0,'residual work stops after publication')
require(run(*race,'cancel','lease_end:2','lease_end:1').running==0,'both stop offline')
require(run(*base,'restore_uncertain','verify:1','commit:1').job=='UNKNOWN','freeze')
require(run('grant','fail:1','grant','fail:2').phase=='FAILED','failed attempts')
require(overlaps and cancelled_running,'coverage')
print(f'{len(seen)} abstract states, {edges} state/event pairs, {overlaps} overlap states, {cancelled_running} cancelled states with residual work. 14 witness traces passed.')
print('Every running bit clears on its own expiry event. Time must advance and local termination must work. No real clocks, persistence, distribution or liveness proof.')
