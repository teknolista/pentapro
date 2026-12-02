import os,sys,json,tempfile,subprocess,hashlib,pathlib,argparse
ap=argparse.ArgumentParser(); ap.add_argument('--upstream',required=True); ap.add_argument('--node',required=True); ap.add_argument('--output',required=True); options=ap.parse_args(); R=pathlib.Path(options.upstream).resolve(); NODE=str(pathlib.Path(options.node).resolve()); SHA='f1cd852f4edce22b8df9548a4df889172ca8ff25'
assert subprocess.check_output(['git','-C',str(R),'rev-parse','HEAD'],text=True).strip()==SHA
assert not subprocess.check_output(['git','-C',str(R),'status','--porcelain','--untracked-files=no'],text=True)
sha=lambda p:hashlib.sha256(pathlib.Path(p).read_bytes()).hexdigest()
P='This specification describes the precise behavior of a synthetic user-facing capability.'
B='The system SHALL store a synthetic record.'
S='#### Scenario: A record is stored\n- **WHEN** a client submits a record\n- **THEN** the record is stored'
def spec(p=P,b=B,s=S,req='Record',before='',after='',sep='\n'):
 return (f'# alpha Specification\n\n## Purpose\n{p}\n\n{before}## Requirements\n### Requirement: {req}\n{b}\n\n{s}\n{after}').replace('\n',sep)
cases={
'valid':spec(), 'purpose_missing':spec().replace('## Purpose\n'+P,'## Introduction\n'+P),'purpose_empty':spec(p=''),
'purpose_terse':spec(p='Does stuff.'),'purpose_tbd':spec(p='TBD'),'purpose_todo':spec(p='TODO'),
'purpose_archive':spec(p='TBD - created by archiving change add-retry-budget. Update Purpose after archive.'),
'purpose_fenced_quote':spec(p='This document explains the archive placeholder and shows its text in a fenced example.\n```text\nTBD - created by archiving change add-retry-budget. Update Purpose after archive.\n```'),
'purpose_real_todo_prose':spec(p='This document tracks TODO markers in a real workflow and explains how users handle them.'),
'purpose_49_utf16':spec(p='a'*47+'😀'),'purpose_50_utf16':spec(p='a'*48+'😀'),'purpose_51_utf16':spec(p='a'*49+'😀'),
'requirements_missing':spec().replace('## Requirements','## Other'), 'requirements_empty':f'# alpha\n\n## Purpose\n{P}\n\n## Requirements\n',
'requirement_no_body':spec(b=''), 'requirement_no_scenario':spec(s=''), 'requirement_only_metadata':spec(b='- **Priority**: high'),
'requirement_header_shall':spec(req='The system SHALL store a record',b='Storage happens reliably.'),
'requirement_lowercase':spec(b='The system shall store a synthetic record.'), 'requirement_must':spec(b='The system MUST store a synthetic record.'),
'requirement_fenced_keyword':spec(b='The system stores data.\n```text\nSHALL store\n```'),
'requirement_body_500_utf16':spec(b='SHALL '+('a'*492)+'😀'),'requirement_body_501_utf16':spec(b='SHALL '+('a'*493)+'😀'),
'scenario_empty':spec(s='#### Scenario: Empty'), 'scenario_and_only':spec(s='#### Scenario: And only\n- **AND** a record exists'),
'scenario_trigger_only':spec(s='#### Scenario: Trigger\n- **WHEN** a client submits a record'),
'scenario_outcome_only':spec(s='#### Scenario: Outcome\n- **THEN** the record is stored'),
'scenario_given_then':spec(s='#### Scenario: Given\n- **GIVEN** a client exists\n- **THEN** the record is stored'),
'scenario_underscore_bold':spec(s='#### Scenario: Styled\n- __When:__ a client acts\n- __Then__ the action completes'),
'scenario_lowercase_plain':spec(s='#### Scenario: Lowercase\n- when a client acts\n- then the action completes'),
'scenario_fenced_steps':spec(s='#### Scenario: Fence\n```text\nWHEN a client acts\nTHEN action completes\n```'),
'scenario_plain_notes':spec(s='#### Notes\nThis is a nonlabeled level-four child.'),
'scenario_name_keyword_only':spec(s='#### Scenario: What happens THEN\n- **WHEN** action starts'),
'fake_scenario_fenced':spec(s='```markdown\n#### Scenario: Fake\n- **WHEN** x\n- **THEN** y\n```'),
'fake_requirement_fenced':spec(before='```markdown\n### Requirement: Fake\n#### Scenario: Fake\n```\n'),
'duplicate_requirements_sections':spec(after='\n## Requirements\n### Requirement: Other\nThe system SHALL act.\n#### Scenario: Act\n- **WHEN** acted\n- **THEN** done\n'),
'delta_header_in_main':spec(after='\n## ADDED Requirements\n### Requirement: Added\nThe system SHALL act.\n#### Scenario: Act\n- **WHEN** acted\n- **THEN** done\n'),
'out_of_section_req':spec(before='### Requirement: Outside\nThe system SHALL act.\n#### Scenario: Outside\n- **WHEN** acted\n- **THEN** done\n'),
 # BOM directly before the first `## Requirements` (Purpose follows): the pinned
 # canonical block reader strips it, while structural checks keep the line offset.
 'bom_first_requirements_with_body':'\ufeff## Requirements\n### Requirement: Save\nNo normative keyword.\n#### Scenario: Save\n- **WHEN** a record is submitted\n- **THEN** it is saved\n\n## Purpose\n'+P+'\n',
 'bom_first_requirements_no_body':'\ufeff## Requirements\n### Requirement: Save\n#### Scenario: Save\n- **WHEN** a record is submitted\n- **THEN** it is saved\n\n## Purpose\n'+P+'\n',
'crlf':spec(sep='\r\n'),'bom': '\ufeff'+spec(), 'unicode_separator_heading':spec(req='Record\u2028name'),
'multilingual_no_english':spec(p='Este documento descreve de maneira clara os resultados desejados para todos os usuários.',b='O sistema deve armazenar o registro sintético.',s='#### Scenario: Sucesso\n- **WHEN** solicitado\n- **THEN** salvo'),
'combined_issues':spec(p='Tiny.',b='It stores data.',s=''),
}
with tempfile.TemporaryDirectory(prefix='engine-i3-oracle-') as t:
 t=pathlib.Path(t); project=t/'project'; home=t/'home'; (project/'openspec/specs/alpha').mkdir(parents=True); (project/'openspec/changes').mkdir(); home.mkdir(); (project/'openspec/config.yaml').write_text('schema: spec-driven\n')
 env={'PATH':str(pathlib.Path(NODE).parent)+':/usr/bin:/bin','HOME':str(home),'XDG_CONFIG_HOME':str(home/'config'),'XDG_DATA_HOME':str(home/'data'),'XDG_CACHE_HOME':str(home/'cache'),'DO_NOT_TRACK':'1','OPENSPEC_TELEMETRY':'0','OPENSPEC_NO_UPDATE_CHECK':'1','NO_COLOR':'1','CI':'1','TERM':'dumb','LANG':'C.UTF-8'}
 def snap(): return {str(p.relative_to(t)):('link:'+os.readlink(p) if p.is_symlink() else sha(p)) for p in t.rglob('*') if p.is_file() or p.is_symlink()}
 results=[]
 for name,md in cases.items():
  (project/'openspec/specs/alpha/spec.md').write_bytes(md.encode('utf-8')); before=snap(); modes={}
  for strict in [False,True]:
   args=['validate','alpha','--type','spec','--json']+(['--strict'] if strict else []); proc=subprocess.run([NODE,str(R/'bin/openspec.js'),*args],cwd=project,env=env,stdin=subprocess.DEVNULL,stdout=subprocess.PIPE,stderr=subprocess.PIPE,timeout=20); raw=proc.stdout.decode('utf8'); error=proc.stderr.decode('utf8').replace(str(project),'<PROJECT>').replace(str(home),'<HOME>'); data=json.loads(raw.replace(str(project),'<PROJECT>').replace(str(home),'<HOME>'))
   for item in data.get('items',[]):
    duration=item.pop('durationMs',None); assert isinstance(duration,(int,float)) and duration>=0
   modes['strict' if strict else 'default']={'exit':proc.returncode,'stderr':error,'json':data,'stdout_final_newline':raw.endswith('\n')}
  after=snap(); assert before==after,(name,'unexpected mutation'); results.append({'id':name,'fixture_utf8':md,'observations':modes})
 out={'source_sha':SHA,'source_clean_tracked':True,'source_note':'untracked ignored build dependencies not authenticated','node_version':subprocess.check_output([NODE,'--version'],text=True).strip(),'node_sha256':sha(NODE),'cli_sha256':sha(R/'bin/openspec.js'),'dist_cli_sha256':sha(R/'dist/cli/index.js'),'platform':'Linux','normalization':'temporary roots replaced; durationMs removed after type/range check','isolation':'fresh temporary HOME/XDG and synthetic project; observed persistent bytes/link targets unchanged per case','cases':results}
 pathlib.Path(options.output).write_text(json.dumps(out,ensure_ascii=False,indent=2)+'\n'); print('Captured',len(results),'fixtures',len(results)*2,'actual calls')
