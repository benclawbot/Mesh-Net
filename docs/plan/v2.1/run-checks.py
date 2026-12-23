"""Run the reproducible model and trial-tool checks. Writes no project files."""
from pathlib import Path
import json,math,sys,subprocess,shutil
root=Path(__file__).resolve().parent
node=shutil.which('node')
if not node:raise SystemExit('Node.js 18+ required')
def execute(*args):
    return subprocess.run(args,cwd=root,check=True,capture_output=True,text=True).stdout
def same(a,b):
    if isinstance(a,dict):return isinstance(b,dict) and a.keys()==b.keys() and all(same(a[k],b[k]) for k in a)
    if isinstance(a,list):return isinstance(b,list) and len(a)==len(b) and all(same(x,y) for x,y in zip(a,b))
    if type(a) in (float,int):return type(b) in (float,int) and math.isclose(a,b,rel_tol=1e-11,abs_tol=1e-12)
    return type(a)==type(b) and a==b
print('Resource Mesh 2.1 | design checks only')
print('Python',sys.version.split()[0],'| Node.js',execute(node,'--version').strip())
live=json.loads(execute(node,'model/mesh-model.js'))
frozen=json.loads((root/'model/scenarios.json').read_text(encoding='utf8'))
if not same(live,frozen):raise SystemExit('Saved and recomputed model output differ')
print('Recomputed default scenario output matches the archived JSON.')
for script in ['model/check-model.py','model/check-boundaries.js','model/check-controls.js','evidence/check-transitions.py','evidence/fixture.py','evidence/check-scorer.py','evidence/check-trial-budget.py']:
    cmd=[node] if script.endswith('.js') else [sys.executable,'-B']
    print('\n'+script)
    print(execute(*cmd,script).strip())
print('\nNo browser rendering, live platform, network, security, physical pilot or production release test is represented by these checks.')
