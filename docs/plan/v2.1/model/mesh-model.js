/* Resource Mesh v2.1 | deterministic scenarios, never telemetry. ES2020, no libraries. */
const Mesh = (() => {
  const base = Object.freeze({rows:100000,trusted:1,margin:10,remainingMiB:32768,extraBytesRow:0,cpus:1,gpus:4,cold:0,mbps:80,modelMB:400,bytesRow:2000,
    cpuRate:20,gpuRate:80,checkRate:20,sample:2,cpuW:55,gpuW:125,clientW:15,checkW:55,
    setup:10,queue:0,waste:0,price:0.25,cpuCHF:0.03,gpuCHF:0.20,gbCHF:0.10,
    enrolled:100,ready:5,share:20,outage:10,efficiency:80,verifiers:1});
  // P(X>=k) for small k. Sum the right tail directly for very small means.
  function tail(n,p,k) {
    if (k<=0) return 1;
    if (n<k || p<=0) return 0;
    if (p>=1) return 1;
    let t=Math.exp(n*Math.log1p(-p)),left=0;
    for(let j=0;j<k;j++){left+=t;t*=((n-j)/(j+1))*(p/(1-p));}
    if(n*p<k){
      let right=t;
      for(let j=k;j<n;j++){t*=((n-j)/(j+1))*(p/(1-p));right+=t;if(t<=right*1e-16)break;}
      return Math.min(1,right);
    }
    return Math.max(0,Math.min(1,1-left));
  }
  function availability(a,n=a.enrolled) {
    const p=a.ready/100,g=p*a.share/100,c=p-g;
    const any=tail(n,p,5);
    const excluded=c===1 ? 0 : Math.pow(1-c,n)*tail(n,g/(1-c),4);
    const shaped= n<5||c<=0||g<=0 ? 0 : Math.max(0,Math.min(any,tail(n,g,4)-excluded));
    return {n,slots:n*p,gpuSlots:n*g,any,shaped,shared:shaped*(1-a.outage/100)};
  }
  function capacity(a,n=a.enrolled) {
    const {slots,gpuSlots}=availability(a,n);
    const compute=((slots-gpuSlots)*a.cpuRate+gpuSlots*a.gpuRate)*a.efficiency/100*3600/a.rows;
    const link=a.mbps/8*1e6*3600/(a.rows*(a.bytesRow+a.extraBytesRow));
    const checks=Math.ceil(a.rows*a.sample/100);
    const audit=checks ? a.verifiers*a.checkRate*3600/checks : null;
    return {compute,link,audit,limit:Math.min(compute,link,audit??Infinity)};
  }
  // Local and remote plans are mutually exclusive. Cold GPU copies share the job path.
  function plan(a,c,g,local=false){
    if(!local&&c+g===0) return null;
    const cold=local?0:Math.max(0,g-(a.gpus-a.cold));
    const rate=local?a.cpuRate:c*a.cpuRate+g*a.gpuRate;
    const work=a.rows/rate/(local?1:1-a.waste/100);
    const dataMB=local?0:(a.bytesRow+a.extraBytesRow)*a.rows/1e6+cold*a.modelMB;
    const wire=dataMB/(a.mbps/8);
    const auditRows=Math.ceil(a.rows*a.sample/100), audit=auditRows/a.checkRate;
    const overhead=local?0:a.setup+a.queue;
    const total=work+wire+audit+overhead;
    const workerWh=(local?a.cpuW:c*a.cpuW+g*a.gpuW)*work/3600;
    const clientWh=local?0:a.clientW*total/3600, auditWh=a.checkW*audit/3600;
    const energy=workerWh+clientWh+auditWh;
    const electricity=a.price*energy/1000;
    const fee=local?0:(a.cpuCHF*c+a.gpuCHF*g)*work/3600+dataMB*a.gbCHF/1000;
    return {kind:local?"local":"remote",eligible:local||dataMB*1e6<=a.remainingMiB*1048576,local,c,g,cold,rate,work,dataMB,wire,auditRows,audit,overhead,total,workerWh,clientWh,auditWh,energy,electricity,fee};
  }
  // Trusted direct is an alternative contract, not two executions on one CPU.
  function direct(a) {
    const work=a.rows/a.checkRate, energy=work*a.checkW/3600;
    return {kind:'trusted',eligible:true,local:true,c:0,g:0,cold:0,rate:a.checkRate,work,
      dataMB:0,wire:0,auditRows:0,audit:0,overhead:0,total:work,workerWh:energy,
      clientWh:0,auditWh:0,energy,electricity:a.price*energy/1000,fee:0};
  }
  function rank(a) {
    a={...base,...a};
    const local=plan(a,0,0,true), trusted=a.trusted?direct(a):null;
    const options=trusted?[trusted,local]:[local];
    for(let g=0;g<=a.gpus;g++)for(let c=0;c<=a.cpus;c++)if(g+c)options.push(plan(a,c,g));
    options.sort((x,y)=>x.total-y.total||x.energy-y.energy||x.dataMB-y.dataMB||x.c+x.g-y.c-y.g);
    const feasible=options.filter(x=>x.eligible);
    const pool=options.find(x=>!x.local&&x.c===a.cpus&&x.g===a.gpus)||null;
    const home=feasible.find(x=>x.local);
    const single=feasible.find(x=>x.local||x.c+x.g===1);
    const split=feasible.find(x=>x.c+x.g>1);
    const fastest=feasible[0];
    const clears=(x,y)=>x&&x.total<y.total&&x.total<=y.total*(1-a.margin/100);
    // Choose one allowed path. Never substitute a primary for a required independent check.
    let best=clears(split,single)?split:clears(single,home)?single:home;
    const replayOnly=a.sample===100&&!trusted;
    if(a.sample===100)best=trusted;
    const reason=replayOnly?'qualification_only':a.sample===100?'trusted_instead_of_replay':
      best!==fastest?'switching_margin':!options.some(x=>x.eligible&&!x.local)?'no_remote_path':'fastest';
    return {local,trusted,single,pool,fastest,best,reason,options};
  }
  function detect(n,s,bad){
    if (s===0||bad===0) return 0;
    if(n-s<bad) return 1;
    let log=0;
    for(let i=0;i<bad;i++)log+=Math.log1p(-s/(n-i));
    return -Math.expm1(log);
  }
  return {base,rank,plan,capacity,availability,detect};
})();
if(typeof module!=='undefined' && module.exports){
  module.exports=Mesh;
  if(require.main===module){
    const cases={};
    for(const [key,overrides] of Object.entries({
      legacy:{sample:0,trusted:0},boundary:{rows:214,trusted:0},boundaryDirect:{rows:214},
      fastFull:{sample:100,gpus:24,mbps:100000},mandatory:{trusted:0,sample:100},
      constrained:{remainingMiB:100},separateStore:{extraBytesRow:2000},owner:{cpus:0,gpus:0,remainingMiB:2048,mbps:10},tiny:{rows:100},warm:{},warmCap:{mbps:10},coldFast:{cold:4},
      coldCap:{mbps:10,cold:4},smallGraphCap:{mbps:10,cold:4,modelMB:90.4},
      full:{sample:100},waste20:{waste:20},waste40:{waste:40},oneGPU:{gpus:1,cpus:0},
      twoGPU:{gpus:2},smallPilot:{gpus:1,cpus:2}})){
      const a={...Mesh.base,...overrides};
      cases[key]={inputs:a,...Mesh.rank(a)};
    }
    const fleet=[10,25,50,100,200,250,500,1000,2000,5000,10000,100000,1000000].map(n=>(
      {...Mesh.availability(Mesh.base,n),...Mesh.capacity(Mesh.base,n)}));
    const detection=[1,10,50,100,150,500].map(bad=>({bad,p:Mesh.detect(100000,2000,bad)}));
    process.stdout.write(JSON.stringify({cases,fleet,detection},null,2)+'\n');
  }
}
