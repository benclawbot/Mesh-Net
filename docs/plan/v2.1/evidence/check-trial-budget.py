"""Reproduce the two timing budgets and exercise the scorer's CSV interface without live data."""
from pathlib import Path
import csv,json,math,subprocess,sys,tempfile
base=Path(__file__).resolve().parent
cases=json.loads((base.parent/'model'/'scenarios.json').read_text())['cases']
for key,with_local,without in [('twoGPU',65.43,22.93),('warm',61.07,18.57)]:
    c=cases[key]
    assert c['best']['g']==c['inputs']['gpus'] and c['best']['c']==1
    assert c['single']['g']==1 and c['single']['c']==0
    seconds=sum(c[k]['total'] for k in ('single','pool','best'))
    assert round(30*(seconds+c['local']['total'])/3600,2)==with_local
    assert round(30*seconds/3600,2)==without
    assert round(30*c['local']['total']/3600,2)==42.50
    size=sum(c[k]['dataMB'] for k in ('single','pool','best'))*30*10**6
    assert size==18*10**9 and math.ceil(size/(2*2**30))==9 and size<32*2**30
print('LAB3 and LAB5 time and traffic budgets reproduced. Three timed arms, 90 runs, 18 GB.')
fields=(base/'Trial-Template.csv').read_text().strip().split(',')
def trial(path,late=False):
    with path.open('w',newline='') as f:
        out=csv.DictWriter(f,fields)
        out.writeheader()
        for s in range(30):
            for arm,plan in [('single','single'),('static','pool'),('candidate','best'),('local','local')]:
                t=cases['twoGPU'][plan]['total']
                out.writerow(dict(trial='primary',cell='dryrun',session=f's{s}',block='1',profile='LAB3',
                    environment_hash='synthetic',build_hash='synthetic',input_hash='synthetic',quality_hash='synthetic',
                    expected_rows=100000,deadline_s=2000,arm=arm,status='ok',
                    elapsed_s=2001 if late and arm=='candidate' and s==29 else t,hard_breaches=0,verified_rows=100000))
    data=subprocess.check_output([sys.executable,'-B',str(base/'score-trial.py'),str(path)])
    return json.loads(data)['cells']['dryrun']
with tempfile.TemporaryDirectory() as temp:
    path=Path(temp)/'synthetic.csv'
    r=trial(path)
    assert r['arms']['local']['late_completed']==30 and r['delivery_screen']=='PASS'
    assert r['screen']=='MEETS_TIME_THRESHOLDS_ONLY' and round(r['static_vs_single']['median'],2)==2.01
    r=trial(path,late=True)
    assert r['candidate_failed_or_late']==1 and r['delivery_screen']==r['screen']=='HOLD'
print('Two synthetic CSV runs passed. Thirty late local results allow delivery. One late candidate blocks it.')
