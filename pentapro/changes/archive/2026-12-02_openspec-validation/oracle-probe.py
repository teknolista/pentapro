#!/usr/bin/env python3
"""Synthetic OpenSpec I3 oracle probe; pass pinned checkout and Node executable."""
import argparse,hashlib,json,os,pathlib,subprocess,tempfile
ap=argparse.ArgumentParser(); ap.add_argument('--upstream',required=True); ap.add_argument('--node',required=True); ap.add_argument('--output',required=True); a=ap.parse_args()
u=pathlib.Path(a.upstream).resolve(); sha=subprocess.check_output(['git','-C',str(u),'rev-parse','HEAD'],text=True).strip()
if sha!='f1cd852f4edce22b8df9548a4df889172ca8ff25': raise SystemExit('upstream revision mismatch')
node=pathlib.Path(a.node).resolve(); version=subprocess.check_output([str(node),'--version'],text=True).strip(); cli=u/'bin/openspec.js'; dist=u/'dist/cli/index.js'
if not cli.is_file() or not dist.is_file(): raise SystemExit('build pinned upstream before running')
def digest(p): return hashlib.sha256(p.read_bytes()).hexdigest()
def snapshot(root):
 return {str(x.relative_to(root)):('link:'+os.readlink(x) if x.is_symlink() else digest(x)) for x in root.rglob('*') if x.is_symlink() or x.is_file()}
with tempfile.TemporaryDirectory(prefix='i3-oracle-',dir='/tmp') as tmp:
 t=pathlib.Path(tmp); proj=t/'project'; home=t/'home'; specs=proj/'openspec/specs/alpha'; specs.mkdir(parents=True); (proj/'openspec/changes').mkdir(); home.mkdir(); path=specs/'spec.md'
 env={**os.environ,'HOME':str(home),'XDG_CONFIG_HOME':str(home/'config'),'XDG_DATA_HOME':str(home/'data'),'XDG_CACHE_HOME':str(home/'cache'),'DO_NOT_TRACK':'1','OPENSPEC_TELEMETRY':'0','OPENSPEC_NO_UPDATE_CHECK':'1','NO_COLOR':'1','CI':'1','TERM':'dumb'}
 base='This specification describes a reliable authentication flow for test users.'
 def doc(purpose=base,body='The system SHALL support login.',scenario='#### Scenario: Login succeeds\n- **WHEN** login is requested\n- **THEN** login succeeds\n'):
  return f'## Purpose\n{purpose}\n\n## Requirements\n### Requirement: Login\n{body}\n\n{scenario}'
 cases=[]
 def add(name,body,args,config=None): cases.append((name,body,args,config))
 for name,body in [('valid',doc()),('warning',doc(purpose='Short.')),('missing_scenario',doc(scenario='')),('missing_purpose','## Requirements\n### Requirement: Login\nThe system SHALL support login.\n')]:
  for opts in ([],['--strict']):
   for output in ([],['--json']): add(name+('-strict' if opts else '')+('-json' if output else '-human'),body,['validate','alpha','--type','spec',*opts,*output])
 for n in (49,50,51):
  add('purpose-'+str(n),doc(purpose='x'*n),['validate','alpha','--type','spec','--json'])
 for n in (47,48):
  add('purpose-astral-units-'+str(n+2),doc(purpose='x'*n+'😀'),['validate','alpha','--type','spec','--json'])
 for n in (480,481,490,491,492,493,494,495,496,497,498,499,500,501):
  add('requirement-body-'+str(n),doc(body='SHALL '+'x'*(n-6)),['validate','alpha','--type','spec','--json'])
 for n in (492,493):
  add('requirement-astral-units-'+str(n+8),doc(body='SHALL '+'x'*n+'😀'),['validate','alpha','--type','spec','--json'])
 add('scenario-no-trigger',doc(scenario='#### Scenario: Login succeeds\n- **THEN** login succeeds\n'),['validate','alpha','--type','spec','--json'])
 add('scenario-no-outcome',doc(scenario='#### Scenario: Login succeeds\n- **WHEN** login is requested\n'),['validate','alpha','--type','spec','--json'])
 add('scenario-fenced-fake',doc(scenario='```md\n#### Scenario: Fake\n- **WHEN** x\n- **THEN** y\n```\n'),['validate','alpha','--type','spec','--json'])
 add('scenario-unlabelled',doc(scenario='#### Notes\nOrdinary prose.\n'),['validate','alpha','--type','spec','--json'])
 add('malformed-config-json',doc(),['validate','alpha','--type','spec','--json'],'schema: [\n')
 add('malformed-config-human',doc(),['validate','alpha','--type','spec'],'schema: [\n')
 add('missing-typed-json',doc(),['validate','missing','--type','spec','--json'])
 add('missing-typed-human',doc(),['validate','missing','--type','spec'])
 results=[]
 for name,body,args,config in cases:
  path.write_text(body,encoding='utf-8'); cfg=proj/'openspec/config.yaml'
  if config is None: cfg.unlink(missing_ok=True)
  else: cfg.write_text(config)
  before={str(x.relative_to(t)): snapshot(x) for x in (proj,home)}
  x=subprocess.run([str(node),str(cli),*args],cwd=proj,env=env,stdin=subprocess.DEVNULL,stdout=subprocess.PIPE,stderr=subprocess.PIPE,timeout=20)
  after={str(x.relative_to(t)): snapshot(x) for x in (proj,home)}
  text=lambda b:b.decode('utf-8','replace').replace(str(proj),'<PROJECT>').replace(str(home),'<HOME>')
  results.append({'name':name,'fixture':body,'config':config,'args':args,'exit':x.returncode,'stdout':text(x.stdout),'stderr':text(x.stderr),'persistent_changes':before!=after})
 result={'source_sha':sha,'node_version':version,'node_sha256':digest(node),'cli_sha256':digest(cli),'dist_entry_sha256':digest(dist),'platform':os.uname().sysname+' '+os.uname().machine,'normalization':'Only temporary project/home absolute paths; durationMs and whitespace retained','cases':results}
 pathlib.Path(a.output).write_text(json.dumps(result,ensure_ascii=False,indent=2)+'\n')
 print(f"{len(results)} cases captured; persistent changes: {sum(i['persistent_changes'] for i in results)}; output {a.output}")
