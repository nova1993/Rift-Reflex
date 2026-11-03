begin;
do $$
declare token text; v_started jsonb; finished jsonb; repeated jsonb; renamed jsonb; payload jsonb; t integer; secs integer; rejected boolean;
times integer[]:=array[60,65,70,80,90,100,110,120,150,165,180];
begin
 v_started:=public.reflex_records('start',repeat('cd',32),'{"name":"Legacy player","completed":[7,7,7,0,0,0,0,0,0,0,0],"settings":{"champion":"Jinx","mode":"aram","tier":0,"hp":3,"hard":false}}');
 assert (v_started->>'rank')::integer=3,'Existing Silver progress must remain Silver';
 renamed:=public.reflex_records('name',repeat('cd',32),'{"name":"Legacy renamed","rank":10}');
 assert (renamed->>'rank')::integer=3,'Renaming cannot change rank';
 for t in 0..10 loop
  token:=repeat('cf',31)||lpad(to_hex(t),2,'0');secs:=times[t+1];
  v_started:=public.reflex_records('start',token,jsonb_build_object('name','Fixture original','settings',jsonb_build_object('champion','Riven','mode','challenges','tier',t,'hp',3,'hard',false)));
  update reflex_private.players set started=now()-make_interval(secs=>secs+5) where id=(v_started->>'id')::uuid;
  payload:=jsonb_build_object('ticket',v_started->>'ticket','result',jsonb_build_object('seconds',secs,'dodged',100,'hits',0,'best',100,'xp',3000,'score',10000,'passed',true,'completedLocations',3,'checkpoints','[]'::jsonb));
  finished:=public.reflex_records('finish',token,payload);
  assert (finished->>'rank')::integer=least(t+1,10),'Every tier must award its correct next rank';
  assert (finished->>'xp')::integer=3000,'XP should be credited once';
  repeated:=public.reflex_records('finish',token,payload);
  assert (repeated->>'duplicate')::boolean and (repeated->>'xp')::integer=3000,'Replay must not award XP again';
  renamed:=public.reflex_records('name',token,'{"name":"Fixture renamed"}');
  assert renamed->>'id'=v_started->>'id' and renamed->>'rank'=finished->>'rank' and renamed->>'xp'=finished->>'xp','Rename must preserve identity, rank and XP';
 end loop;
 assert not has_table_privilege('anon','reflex_private.players','SELECT'),'Private players must be unreadable';
 assert not has_table_privilege('anon','reflex_private.records','INSERT'),'Direct score insertion must be denied';
 assert not exists(select 1 from pg_proc p join pg_namespace n on n.oid=p.pronamespace where n.nspname='public' and p.proname='reflex_records' and p.prosecdef),'Public API must use invoker security';
 rejected:=false;begin perform public.reflex_records('start','short','{}');exception when others then rejected:=true;end;assert rejected,'Malformed tokens must fail';
 rejected:=false;begin perform public.reflex_records('finish',token,'{"ticket":"00000000-0000-0000-0000-000000000000","result":{}}');exception when others then rejected:=true;end;assert rejected,'A forged ticket must fail';
 assert jsonb_array_length(public.reflex_records('board','','{}')->'rows')>=11,'Public leaderboard should show qualifying test results';
end $$;
set local role anon;
select jsonb_array_length(public.reflex_records('board','','{}')->'rows') as visible_rows;
reset role;
rollback;
select 'PASS: all 11 ranks, XP, duplicate rejection, renaming, private tables and public leaderboard. Test data rolled back.' as verification;
