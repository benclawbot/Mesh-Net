/* Local unit test of our own calculator's event handlers with a small test double.
   No live browser, layout, device, filesystem download or network is exercised. */
'use strict';
const fs=require('fs'),path=require('path'),assert=require('assert').strict;
let html=fs.readFileSync(path.join(__dirname,'..','Resource-Mesh-Calculator-v2.1.html'),'utf8');
const script=html.split('<script>')[1].split('</script>')[0];
const nodes={};
let clickCount=0,fileName='',exported,revoked='';
function makeElement(){
  return {children:[],click(){clickCount++;fileName=this.download;assert.equal(this.href,'blob:unit-test')},validity:{valid:true},addEventListener(e,h){this[e]=h},
    appendChild(x){this.children.push(x)},setAttribute(k,v){this[k]=v},
    get valueAsNumber(){return Number(this.value)},
    insertAdjacentHTML(position,text){const id=text.match(/<input[^>]* id="(\w+)"/)[1];nodes[id]=makeElement()}
  };
}
for (const [,id] of html.split('<script>')[0].matchAll(/ id="(\w+)"/g))nodes[id]=makeElement();
const document={getElementById(id){assert(nodes[id],id);return nodes[id]},createElement:makeElement};
const vm=require('node:vm');
const context=vm.createContext({document,Blob,
  URL:{createObjectURL(blob){exported=blob;return 'blob:unit-test'},revokeObjectURL(url){revoked=url}},
  setTimeout(cb,ms){assert(ms>=1000);cb()}
});
vm.runInContext(script,context,{timeout:2000});
const cases=['2.01×','3.25×','Trusted direct','Checked CPU','1 CPU + 2 GPU','1.87×','Trusted direct','Hold','5m 24s','Trusted direct'];
assert.equal(cases.length,nodes.presets.children.length);
for(const [i,str] of cases.entries()){
  nodes.presets.children[i].onclick();assert(nodes.headline.innerHTML.includes(str));
  assert(!nodes.answer.hidden);assert(!nodes.headline.innerHTML.includes('NaN'));
}
nodes.reset.onclick();nodes.cold.value=5; nodes.cold.input();assert(nodes.answer.hidden&&nodes.download.disabled);
nodes.cold.value=0;nodes.gpus.value=0; nodes.cpus.value=0;nodes.cold.input();
assert(nodes.reason.textContent.includes('No remote workers'));
nodes.rows.validity.valid=false;nodes.rows.input();assert(nodes.answer.hidden);
nodes.rows.validity.valid=true;nodes.reset.onclick();assert(nodes.headline.innerHTML.includes('2.01×'));
assert.equal(JSON.parse(vm.runInContext('JSON.stringify(payload)',context)).plans.best.g,2);
nodes.sample.value=100;nodes.sample.input();assert(nodes.headline.innerHTML.includes('Trusted direct'));
nodes.trusted.value=0;nodes.trusted.change();assert(nodes.headline.innerHTML.includes('Hold'));
nodes.reset.onclick();nodes.remainingMiB.value=1;nodes.remainingMiB.input();assert(nodes.reason.textContent.includes('allowance'));
nodes.presets.children[3].onclick();assert(nodes.reason.textContent.includes('Switching'));
nodes.margin.value=0;nodes.margin.input();assert(nodes.headline.innerHTML.includes('1 CPU + 4 GPU'));
(async()=>{
 for(const button of nodes.presets.children){
   button.onclick();let data=JSON.parse(vm.runInContext('JSON.stringify(payload)',context));
   exported=null;revoked='';nodes.download.onclick();
   assert.equal(fileName,'mesh-scenario-v2.1.json');assert.equal(exported.type,'application/json');
   assert.deepEqual(JSON.parse(await exported.text()),data);
   assert.equal(revoked,'blob:unit-test');
 }
 nodes.cold.value=10;nodes.cold.input();assert(nodes.download.disabled);nodes.download.onclick();
 assert.equal(clickCount,10);
 console.log('10 presets and JSON Blob round trips passed, plus invalid input, no peers, reset and margin controls. Rendering and actual browser downloads are outside this unit test.');
})().catch(err=>{console.error(err);process.exitCode=1});
