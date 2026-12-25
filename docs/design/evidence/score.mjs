// Question: can plain git tell on which release branches a change landed? Truth: GitHub's port pull requests.
// Evidence, strongest first: same commit reachable; "cherry picked from commit" trailer; same patch-id; same author+subject.
import {spawnSync} from 'node:child_process';import fs from 'node:fs';
const D=JSON.parse(fs.readFileSync('../map/app-data.json')),dir={ui:'dspace-angular.git',backend:'DSpace.git'},BR=['dspace-10_x','dspace-9_x','dspace-8_x'];
const git=(r,a,input)=>{const p=spawnSync('git',['-C',dir[r],...a],{encoding:'utf8',maxBuffer:1<<29,input});if(p.status)throw Error(a.join(' ')+p.stderr);return p.stdout};
const norm=s=>s.toLowerCase().replace(/[^a-z0-9]+/g,' ').trim();const idx={};const t0=Date.now();
const patchIds=(r,range)=>{const f='pid-'+r+'.json';if(fs.existsSync(f))return new Map(JSON.parse(fs.readFileSync(f)));const m=new Map(git(r,['patch-id','--stable'],git(r,['log','-p','--no-merges','--format=commit %H',...range])).trim().split('\n').filter(Boolean).map(l=>l.split(' ')).map(([p,c])=>[c,p]));fs.writeFileSync(f,JSON.stringify([...m]));return m};
for(const r in dir){const pid=patchIds(r,['main',...BR]);idx[r]={pid,b:{}};
 for(const b of BR){const s={sha:new Set(git(r,['rev-list',b]).trim().split('\n')),pick:new Map(),patch:new Map(),subj:new Map()};
  for(const rec of git(r,['log','--no-merges','--format=%H%x1f%an%x1f%s%x1f%b%x1e',b]).split('\x1e')){const [h,an,su,bo]=rec.trim().split('\x1f');if(!h)continue;for(const m of (bo||'').matchAll(/cherry picked from commit ([0-9a-f]{7,40})/g))s.pick.set(m[1],h);if(pid.get(h))s.patch.set(pid.get(h),h);s.subj.set(norm(su)+'|'+an,h)}idx[r].b[b]=s}}
const tIndex=Date.now()-t0;const miss=[];const tally={},rows=[];let noMerge=0;
for(const c of D.changes)for(const p of c.parts){const r=p.r,m=git(r,['log','main','--merges','--format=%H','--grep','^Merge pull request #'+p.n+' ']).trim().split('\n')[0];
 const cs=m?git(r,['rev-list','--no-merges',m+'^1..'+m+'^2']).trim().split('\n').filter(Boolean):git(r,['log','main','--first-parent','--no-merges','--format=%H','--grep','(#'+p.n+')$']).trim().split('\n').filter(Boolean);
 if(!cs.length){noMerge++;miss.push(p.id+' '+p.d);continue}
 const meta=new Map(git(r,['log','--no-walk','--format=%H%x1f%an%x1f%s',...cs]).trim().split('\n').map(l=>l.split('\x1f')).map(([h,a,s])=>[h,norm(s)+'|'+a]));
 for(const b of BR){const s=idx[r].b[b],how=cs.map(h=>s.sha.has(h)?'same':s.pick.has(h)?'pick':s.patch.has(idx[r].pid.get(h))?'patch':s.subj.has(meta.get(h))?'subject':'');
  const n=how.filter(Boolean).length,strong=how.filter(x=>x&&x!=='subject').length;const mine=n===0?'none':strong===cs.length?'landed':n===cs.length?'landed-check':'partly';const truth=p.land[b]?p.land[b][0]:'NONE';
  tally[truth+' -> '+mine]=(tally[truth+' -> '+mine]||0)+1;rows.push({id:p.id,b,truth,mine,cs:cs.length,how:how.join(','),pr:p.land[b]?.[1],t:c.t.slice(0,60)})}}
console.log({indexMs:tIndex,totalMs:Date.now()-t0,noMergeFound:noMerge});console.table(tally);console.log('no merge:',miss.join(', '));
console.log('DISAGREE');for(const x of rows.filter(x=>(x.truth==='MERGED')!==(x.mine!=='none')))console.log(x.id,x.b,x.truth,x.pr||'','->',x.mine,`${x.cs} commits`,x.how.slice(0,60),'|',x.t);
console.log('PARTLY / CHECK');for(const x of rows.filter(x=>x.mine==='partly'||x.mine==='landed-check').slice(0,30))console.log(x.id,x.b,x.truth,x.pr||'','->',x.mine,x.cs,x.how.slice(0,80),'|',x.t);
