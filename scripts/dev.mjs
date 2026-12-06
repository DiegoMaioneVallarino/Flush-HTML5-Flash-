import http from 'node:http';
import {openBridge,handleBridge} from './bridge-process.mjs';
import fs from 'node:fs/promises';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { createRequire } from 'node:module';
const require = createRequire(import.meta.url);
const ts = require('../tools/typescript/typescript.cjs');
const root = path.resolve(fileURLToPath(new URL('..', import.meta.url)));
const portArg = process.argv.findIndex(x => x === '--port');
const port = portArg < 0 ? 5173 : Number(process.argv[portArg + 1]);
if (!Number.isInteger(port) || port < 1 || port > 65535) throw new Error('Puerto inválido');
const engineArg=process.argv.indexOf('--engine');
const write=process.argv.includes('--engine-write');
if(write&&engineArg<0)throw Error("--engine-write requires --engine executable");
const hostArgs=write?[]:['--read-only'];
for(const flag of ['--project','--new-project']){const i=process.argv.indexOf(flag);if(i>=0){if(engineArg<0||!process.argv[i+1]||process.argv[i+1].startsWith('--'))throw Error(`${flag} requires --engine and a path`);hostArgs.push(flag,path.resolve(process.argv[i+1]));}}
if(hostArgs.includes('--project')&&hostArgs.includes('--new-project'))throw Error('Choose one project');
if(hostArgs.includes('--new-project')&&!write)throw Error('--new-project requires --engine-write');
const bridge=engineArg<0?null:openBridge(process.argv[engineArg+1],hostArgs);
const mimes = { '.html':'text/html; charset=utf-8', '.css':'text/css; charset=utf-8', '.js':'text/javascript; charset=utf-8', '.mjs':'text/javascript; charset=utf-8', '.json':'application/json; charset=utf-8', '.svg':'image/svg+xml', '.png':'image/png' };
const server = http.createServer(async (req,res) => {
  try {
    if(req.url==='/__engine')return await handleBridge(req,res,bridge,port,write);
    if (!['GET','HEAD'].includes(req.method)) {res.writeHead(405); return res.end();}
    const url = new URL(req.url, 'http://127.0.0.1');
    const p = decodeURIComponent(url.pathname);
    let base, relative;
    if (p === '/') {base=root; relative='index.html';}
    else if (p.startsWith('/apps/editor/src/')) {base=path.join(root,'apps/editor/src'); relative=p.slice('/apps/editor/src/'.length);}
    else if (p.startsWith('/packages/editor-ui/src/')) {base=path.join(root,'packages/editor-ui/src'); relative=p.slice('/packages/editor-ui/src/'.length);}
    else if (p.startsWith('/packages/contracts/src/')) {base=path.join(root,'packages/contracts/src'); relative=p.slice('/packages/contracts/src/'.length);}
    else if (p.startsWith('/packages/engine-bridge/src/')) {base=path.join(root,'packages/engine-bridge/src'); relative=p.slice('/packages/engine-bridge/src/'.length);}
    else if (p.startsWith('/vendor/')) {base=path.join(root,'public','vendor'); relative=p.slice(8);}
    else {res.writeHead(404);return res.end('Not found');}
    const file=path.resolve(base,relative);
    if (file!==base && !file.startsWith(base+path.sep)) {res.writeHead(403);return res.end();}
    let ext=path.extname(file), content=await fs.readFile(file);
    if (['.ts','.tsx'].includes(ext)) {
      const compiled=ts.transpileModule(content.toString(), {fileName:file,compilerOptions:{target:ts.ScriptTarget.ES2022,module:ts.ModuleKind.ESNext,jsx:ts.JsxEmit.React,esModuleInterop:true}});
      content=compiled.outputText; ext='.js';
    }
    res.writeHead(200,{'Content-Type':mimes[ext]??'application/octet-stream','Cache-Control':'no-store','X-Content-Type-Options':'nosniff'});
    res.end(req.method==='HEAD'?undefined:content);
  } catch (err) {res.writeHead(err.code==='ENOENT'?404:500);res.end(err.code==='ENOENT'?'Not found':'Local server error');console.error(err.message);}
});
server.on('close',()=>bridge?.close());
for(const sig of ['SIGINT','SIGTERM'])process.once(sig,()=>{bridge?.close();server.close(()=>process.exit(0));});
server.on('error', err=>{console.error(err.code==='EADDRINUSE'?'Puerto ocupado. Usa npm run dev -- --port 5174':err.message);bridge?.close();process.exitCode=1;});
server.listen(port,'127.0.0.1',()=>console.log(`\n  FLUSH · Offline Dev Server\n  Local: http://127.0.0.1:${port}/\n  No requiere npm install. Recarga el navegador después de editar.\n  Ctrl+C para detener.\n`));
