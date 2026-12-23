"""Synthetic regressions for Resource Mesh 2.1. No hardware observations."""
from pathlib import Path
import runpy
m=runpy.run_path(str(Path(__file__).with_name('score-trial.py')))
checks=0
def check(condition):
    global checks
    if not condition:raise AssertionError('scorer case '+str(checks+1))
    checks+=1
def row(a,t,i,mode='primary',size=100000,name='A'):
    r={k:'test' for k in m['REQUIRED']}
    r.update(trial=mode,cell=name,session=str(i),block=str(i),arm=a,status='ok',elapsed_s=str(t),interruption_to_start_s=str(t),hard_breaches='0',verified_rows=str(size),expected_rows=str(size),deadline_s='2000')
    return r
def score(rows):return m['score'](rows)['cells']['A']
def broken(rows):
    try:score(rows)
    except ValueError:check(True);return
    check(False)
rows=[row(a,t,i) for i in range(30) for a,t in zip(['single','static','candidate'],[1380,700,685])]
local=[row('local',5100,i) for i in range(30)]
a=score(rows+local)
check(a['screen']=='MEETS_TIME_THRESHOLDS_ONLY' and a['arms']['local']['late_completed']==30)
check(a['static_vs_single']['median']==1380/700)
check(score(rows)['screen']==a['screen'])
check(score(rows[:-1])['screen']=='HOLD')
check(score([dict(x,session='one') for x in rows])['screen']=='HOLD')
check(score([dict(x,hard_breaches='1') if x['arm']=='single' else x for x in rows])['screen']=='HOLD')
check(score([dict(x,elapsed_s='2100') if x['arm']=='single' else x for x in rows])['screen']==a['screen'])
check(score([dict(x,elapsed_s='2001') if x['arm']=='candidate' else x for x in rows])['screen']=='HOLD')
check(score([dict(x,status='timeout') if x['arm']=='candidate' else x for x in rows])['screen']=='HOLD')
check(score([dict(x,status='failed') if x['arm']=='static' else x for x in rows])['screen']=='DELIVERY_ONLY_RATIOS_INCONCLUSIVE')
check(score([dict(x,status='timeout') if x['arm']=='single' else x for x in rows])['delivery_screen']=='PASS')
check(score(rows+[dict(x,status='rejected') for x in local])['screen']==a['screen'])
for k,v in [('deadline_s','2001'),('verified_rows','42'),('expected_rows','1000'),('quality_hash','new'),('elapsed_s','nan'),('hard_breaches','-1'),('session','')]:
    broken([dict(rows[0],**{k:v})]+rows[1:])
broken([]);broken(rows+rows[:1])
both=[row(a,t,i,'comparison',size,name) for name,size in [('A',100),('B',10000)] for i in range(3) for a,t in zip(m['ARMS'],[18,15,12])]
z=m['score'](both)['cells']
check(z['A']['expected_rows']==100 and z['B']['expected_rows']==10000)
check(z['B']['screen']=='DESCRIPTIVE_ONLY' and z['B']['static_vs_single']['median']==1.2)
same=[dict(x,block='extra',elapsed_s='1370' if x['arm']=='candidate' else x['elapsed_s']) for x in rows[:3]]
check(score(rows+same)['single_vs_candidate']['sessions']==30)
check(score(rows+same)['single_vs_candidate']['pairs']==31)
v=m['ci']({'1':[2]*5,'2':[1],'3':[1]})
check(v['median']==1 and v['sessions']==3)
loss=[row('candidate',90 if i==0 else 61,i,'recovery') for i in range(100)]
check(score(loss)['screen']=='MEETS_RECOVERY_THRESHOLDS_ONLY')
check(score(loss[:-1])['screen']=='HOLD')
loss[1]['status']='failed'
check(score(loss)['screen']=='HOLD' and score(loss)['under_90s']==98)
broken([dict(x,session='same') for x in loss])
clean=[row('candidate',10,i,'clean',100) for i in range(300)]
check(score(clean)['screen']=='MEETS_CLEAN_PANEL_ONLY')
check(score(clean[:-1])['screen']=='HOLD')
clean[1]['status']='false_dispute'
check(score(clean)['screen']=='HOLD')
clean[1]['status']='disputed'
check(score(clean)['upper95'] is None)
print(f'{checks} synthetic scorer regressions passed. Late comparison retained, candidate misses held, arbitrary cell sizes and session clustering checked.')
