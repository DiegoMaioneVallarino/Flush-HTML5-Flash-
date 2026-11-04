const fs=require('node:fs'),vm=require('node:vm'),assert=require('node:assert/strict');
const runtime=fs.readFileSync(__dirname+'/../dist/runtime.js','utf8');
const context={};vm.createContext(context);vm.runInContext(runtime,context);
const base={id:'a',x:0,y:0,w:100,h:100,rotation:0,opacity:1,keys:[{f:1,x:0,y:0,w:100,h:100,rotation:0,opacity:1},{f:11,x:100,y:50,w:200,h:200,rotation:90,opacity:.5}]};
assert.equal(context.sampleNode(base,6).x,50);
assert.equal(context.sampleNode(base,6).rotation,45);
assert.equal(context.sampleNode(base,-5).x,0);
assert.equal(context.sampleNode(base,30).x,100);
assert.equal(context.sampleNode({...base,ease:'hold'},6).x,0);
assert.equal(context.sampleNode({...base,ease:'smooth'},6).x,50);
assert.equal(context.hitNode([{...base,keys:[]}],1,50,50).id,'a');
assert.equal(context.hitNode([{...base,keys:[],locked:true}],1,50,50),null);
assert.equal(context.hitNode([{...base,keys:[],hidden:true}],1,50,50),null);
assert.equal(context.hitNode([{...base,keys:[]}],1,150,50),null);
const m=context.mulMat([2,0,0,2,10,20],[1,0,0,1,5,5]);assert.equal(JSON.stringify(m),'[2,0,0,2,20,30]');
// Export runtime is self-contained and syntactically valid, including the class.
new vm.Script(runtime+'\nrunPlayer({});');
console.log('12 runtime checks passed: interpolation, bounds, hold/smooth, hit testing and affine composition.');
