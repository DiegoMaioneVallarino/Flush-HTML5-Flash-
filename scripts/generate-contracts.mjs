import fs from 'node:fs';
const rust = fs.readFileSync(new URL('../engine/crates/flush-engine/src/wire.rs',import.meta.url),'utf8');
const schema = rust.match(/pub const TYPESCRIPT_SCHEMA:&str=r###"([\s\S]*?)"###;/)?.[1];
if (!schema) throw Error('Rust wire schema not found');
const target = new URL('../packages/contracts/src/generated.ts',import.meta.url);
if (process.argv.includes('--check')) {if(fs.readFileSync(target,'utf8')!==schema) throw Error('Generated contracts out of sync');}
else fs.writeFileSync(target,schema);
