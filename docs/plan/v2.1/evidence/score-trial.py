"""Resource Mesh 2.1. Statistical screens only. See Acceptance.md for the trial contract."""
import csv,sys,statistics,random,json,math
from collections import defaultdict,Counter
from pathlib import Path
REQUIRED=Path(__file__).with_name("Trial-Template.csv").read_text().strip().split(',')
ARMS=('single','static','candidate')
def positive(x,zero=False):
    v=float(x)
    if not math.isfinite(v) or v<0 or (not zero and v==0):raise ValueError('invalid duration')
    return v
def integer(x):
    s=str(x).strip()
    if not s.isascii() or not s.isdigit():raise ValueError('expected a nonnegative integer')
    return int(s)
def ci(session_values):
    """Independent unit = one session. Each contributes one median paired ratio."""
    v=[statistics.median(session_values[s]) for s in sorted(session_values)]
    ans=dict(sessions=len(v),pairs=sum(map(len,session_values.values())),
             median=statistics.median(v) if v else None,lo95=None,hi95=None)
    if len(v)>=2:
        r=random.Random(20261222)
        if min(v)==max(v):ans.update(lo95=v[0],hi95=v[0])
        else:
            z=sorted(statistics.median(r.choices(v,k=len(v))) for _ in range(10000))
            ans.update(lo95=z[249],hi95=z[9749])
    return ans
def lower(hits,n):
    """Clopper-Pearson one-sided 95% lower limit for independent successes."""
    if hits==0:return 0.
    if hits==n:return .05**(1/n)
    lo,hi=0.,1.
    lg=[math.lgamma(n+1)-math.lgamma(i+1)-math.lgamma(n-i+1) for i in range(hits,n+1)]
    for _ in range(55):
        p=(hi+lo)/2
        total=math.fsum(math.exp(t+i*math.log(p)+(n-i)*math.log1p(-p)) for i,t in enumerate(lg,start=hits))
        if total>.05:hi=p
        else:lo=p
    return (lo+hi)/2
def compare(blocks,x,y):
    values=defaultdict(list)
    for (s,_),b in blocks.items():
        if b.get(x,{}).get('time') and b.get(y,{}).get('time'):
            values[s].append(b[x]['time']/b[y]['time'])
    z=ci(values)
    z['unpaired_blocks']=len(blocks)-z['pairs']
    z['claimable']=not z['unpaired_blocks'] and z['sessions']>=30
    return z
def summarize(t,blocks,breaches,rows,d):
    arms=sorted({k for b in blocks.values() for k in b})
    sessions={s for s,_ in blocks}
    report=dict(trial=t,expected_rows=rows,deadline_s=d,blocks=len(blocks),sessions=len(sessions),
        hard_breaches=breaches,screen='HOLD')
    byarm={}
    for k in arms:
        rec=[b[k] for b in blocks.values() if k in b]
        tallies=Counter(x['status'] for x in rec)
        late=sum(x['late'] for x in rec)
        byarm[k]=dict(status=dict(tallies),late_completed=late,on_time=tallies['ok']-late,
                      actual_runs=len(rec),failed=len(rec)-tallies['ok'])
    report['arms']=byarm
    if t in ('primary','comparison'):
        for left,right,key in [('single','candidate','single_vs_candidate'),('static','candidate','static_vs_candidate'),
                               ('single','static','static_vs_single'),('local','candidate','local_vs_candidate')]:
            if left=='local' and 'local' not in arms:continue
            stat=compare(blocks,left,right)
            stat['ratio']=left+'_seconds / '+right+'_seconds'
            report[key]=stat
        bad=sum('candidate' not in b or b['candidate']['status']!='ok' or b['candidate']['late'] for b in blocks.values())
        missing=sum(any(a not in b for a in ARMS) for b in blocks.values())
        report.update(candidate_failed_or_late=bad,missing_required_blocks=missing)
        enough=len(sessions)>=30 and len(blocks)>=30
        delivery='PASS' if not (bad or breaches) and enough else 'HOLD'
        report['delivery_screen']=delivery
        cs,ct,st=[report[k] for k in ('single_vs_candidate','static_vs_candidate','static_vs_single')]
        report['static_time_screen']='PASS' if (not breaches and st['claimable'] and st['lo95']>=1.5
            and byarm['static']['on_time']==len(blocks)) else 'INSUFFICIENT_OR_BELOW_TARGET'
        report['ratios_sufficient']=cs['claimable'] and ct['claimable']
        if t=='comparison':
            report['screen']='DESCRIPTIVE_ONLY' if not (breaches or missing or bad) else 'HOLD'
        elif delivery=='PASS' and not missing:
            if not report['ratios_sufficient']:report['screen']='DELIVERY_ONLY_RATIOS_INCONCLUSIVE'
            elif cs['lo95']>=1.5 and ct['lo95']>=.95:report['screen']='MEETS_TIME_THRESHOLDS_ONLY'
            else:report['screen']='BELOW_TIME_THRESHOLDS'
    else:
        if len(sessions)!=len(blocks):raise ValueError('recovery and clean qualification need distinct independent sessions')
        n=len(blocks)
        if t=='recovery':
            times=sorted(b['candidate']['restart'] for b in blocks.values())
            count=sum(x<90 for x in times);p95=times[math.ceil(.95*n)-1];lb=lower(count,n)
            report.update(under_90s=count,p95_s=p95 if math.isfinite(p95) else 'unrecovered',lower95=lb)
            if n>=100 and p95<90 and lb>=.95 and not breaches:report['screen']='MEETS_RECOVERY_THRESHOLDS_ONLY'
        else:
            false=sum(b['candidate']['status']=='false_dispute' for b in blocks.values())
            unqualified=sum(b['candidate']['status'] not in ('ok','false_dispute') for b in blocks.values())
            upper=1-lower(n-false,n) if not unqualified else None
            report.update(false_disputes=false,unresolved=unqualified,upper95=upper)
            if n>=300 and not (breaches or unqualified or false) and upper<=.01:report['screen']='MEETS_CLEAN_PANEL_ONLY'
    return report
def score(records):
    cells={};spec={};violations=0;primary_names=set()
    for i,row in enumerate(records,2):
        if None in row or any(row.get(k) is None or not str(row[k]).strip() for k in REQUIRED[:13]+['hard_breaches']):
            raise ValueError(f'row {i} missing or unexpected required data')
        t,cell,session,block,arm,status=(str(row[k]).strip() for k in ('trial','cell','session','block','arm','status'))
        if t not in ('primary','comparison','recovery','clean'):raise ValueError('unknown trial')
        if t=='primary':primary_names.add(cell)
        if len(primary_names)>1:raise ValueError('only one preregistered primary cell per file')
        if arm not in (ARMS+('local',) if t in ('primary','comparison') else ('candidate',)):raise ValueError('bad arm')
        if status not in ('ok','failed','timeout','rejected','disputed') and not (t=='clean' and status=='false_dispute'):
            raise ValueError('bad status')
        target=integer(row['expected_rows']);deadline=positive(row['deadline_s'])
        if not target:raise ValueError('empty target')
        sig=(t,*(str(row[k]).strip() for k in REQUIRED[4:9]),target,deadline)
        if sig!=spec.setdefault(cell,sig):raise ValueError('one cell must have one type, profile, environment, build, input, assurance, target size and deadline')
        b=cells.setdefault(cell,{}).setdefault((session,block),{})
        if arm in b:raise ValueError('repeated arm in one session and block')
        violations+=integer(row['hard_breaches'])
        tm=None;restart=math.inf
        if status=='ok':
            if t=='recovery':restart=positive(row['interruption_to_start_s'],True)
            else:
                if integer(row['verified_rows'])!=target:raise ValueError('successful result has wrong row count')
                tm=positive(row['elapsed_s'])
        elif row.get('elapsed_s') not in (None,''):positive(row['elapsed_s'],True)
        b[arm]=dict(status=status,time=tm,restart=restart,late=tm is not None and tm>deadline)
    if not cells:raise ValueError('empty trial log')
    return {'warning':'Screen only. Check preregistration, independent sessions, workload, quarantine and safety evidence.',
            'hard_breaches_file':violations,'cells':{k:summarize(spec[k][0],v,violations,*spec[k][-2:]) for k,v in cells.items()}}
if __name__=='__main__':
    if len(sys.argv)!=2:raise SystemExit('Usage: python3 score-trial.py populated.csv')
    try:
        with open(sys.argv[1],encoding='utf-8-sig',newline='') as f:
            reader=csv.DictReader(f)
            if reader.fieldnames!=REQUIRED:raise ValueError('use 2.1 Trial-Template.csv headers in order')
            print(json.dumps(score(reader),indent=2,allow_nan=False))
    except (ValueError,TypeError,KeyError,OverflowError) as e:raise SystemExit(f'HOLD. {e}')

