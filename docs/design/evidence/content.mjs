// Second evidence: are the lines this change added present in the branch's files, and the lines it removed gone?
import {spawnSync} from 'node:child_process';import fs from 'node:fs';
const D=JSON.parse(fs.readFileSync('../map/app-data.json')),dir={ui:'dspace-angular.git',backend:'DSpace.git'},BR=['dspace-10_x','dspace-9_x','dspace-8_x'];
const run=(r,a)=>spawnSync('git',['-C',dir[r],...a],{encoding:'utf8',maxBuffer:1<<28});const rows=[];let calls=0;const t0=Date.now();const cache=new Map();
const file=(r,b,f)=>{const k=r+b+f;if(!cache.has(k)){calls++;const p=run(r,['show',b+':'+f]);cache.set(k,p.status?null:new Map(p.stdout.split('\n').reduce((m,l)=>{l=l.trim();m.set(l,(m.get(l)||0)+1);return m},new Map())))}return cache.get(k)};
const solid=l=>l.replace(/[^A-Za-z0-9]/g,'').length>=6; // "}" or "return;" prove nothing
for(const c of D.changes)for(const p of c.parts){const r=p.r,m=run(r,['log','main','--merges','--format=%H','--grep','^Merge pull request #'+p.n+' ']).stdout.trim().split('\n')[0];if(!m)continue;
 const diff=run(r,['diff','-U0','--no-renames',m+'^1',m]).stdout;const by={};let f='';for(const l of diff.split('\n')){if(l.startsWith('+++ ')||l.startsWith('--- ')){if(l[4]!=='/')f=l.slice(6);by[f]??={a:[],d:[]};continue}if(l[0]==='+'&&solid(l.slice(1)))by[f].a.push(l.slice(1).trim());else if(l[0]==='-'&&solid(l.slice(1)))by[f].d.push(l.slice(1).trim())}
 for(const b of BR){let a=0,ah=0,d=0,dh=0;for(const [f,x] of Object.entries(by)){const t=file(r,b,f),base=file(r,m+'^1',f);const added=new Set(x.a),gone=x.d.filter(l=>!added.has(l));
   for(const l of x.a)if(!(base?.get(l))){a++;if(t?.get(l))ah++}for(const l of gone)if(t){d++;if((t.get(l)||0)<(base?.get(l)||1))dh++}}
  rows.push({id:p.id,b,truth:p.land[b]?.[0]||'NONE',a,ah,d,dh,s:a+d?(ah+dh)/(a+d):null,t:c.t.slice(0,58)})}}
console.log({ms:Date.now()-t0,fileReads:calls,rows:rows.length});
const bucket=s=>s===null?'no lines':s>=.9?'90-100%':s>=.6?'60-90%':s>=.25?'25-60%':'0-25%';const T={};for(const x of rows){const k=bucket(x.s);T[k]??={MERGED:0,OPEN:0,NONE:0};T[k][x.truth]++}console.table(T);
console.log('SURPRISES');for(const x of rows.filter(x=>x.s!==null&&((x.truth==='MERGED'&&x.s<.9)||(x.truth!=='MERGED'&&x.s>=.6))))console.log(x.id,x.b,x.truth,Math.round(x.s*100)+'%',`added ${x.ah}/${x.a} removed ${x.dh}/${x.d}`,'|',x.t);
fs.writeFileSync('content.json',JSON.stringify(rows));
