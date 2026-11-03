begin;
create schema if not exists reflex_private;
revoke all on schema reflex_private from public;
create table reflex_private.players (
 token_hash text primary key, id uuid not null default gen_random_uuid() unique,
 name text not null, rank integer not null default 0 check(rank between 0 and 10),
 xp bigint not null default 0 check(xp>=0), runs integer not null default 0,
 ticket uuid, started timestamptz, settings jsonb, last_ticket uuid,
 updated timestamptz not null default now()
);
create table reflex_private.records (
 player uuid references reflex_private.players(id) on delete cascade,
 board text not null, champion text not null, score integer not null,
 tier integer not null, rate integer not null, best integer not null,
 seconds integer not null, updated timestamptz not null default now(),
 primary key(player,board)
);
create index records_ranking on reflex_private.records(board,score desc,updated,player);
create table reflex_private.earned (
 player uuid references reflex_private.players(id) on delete cascade,
 achievement text not null, primary key(player,achievement)
);
create table reflex_private.community(achievement text primary key,players bigint not null default 0);
create table reflex_private.budget(day date primary key,starts integer not null default 0);
alter table reflex_private.players enable row level security;
alter table reflex_private.records enable row level security;
alter table reflex_private.earned enable row level security;
alter table reflex_private.community enable row level security;
alter table reflex_private.budget enable row level security;
revoke all on all tables in schema reflex_private from public,anon,authenticated;

-- Only this narrowly scoped function can reach the private tables. No personal
-- contact information, IP addresses, browser fingerprints or raw tokens persist.
create function reflex_private.api(action text,token text,payload jsonb)
returns jsonb language plpgsql security definer set search_path=''
as $$
declare
 p reflex_private.players%rowtype; h text; n text; b text; c text;
 s jsonb; r jsonb; e jsonb; a text; achievements text[]:='{}';
 t integer; hp integer; hard boolean; secs numeric; dodges integer; hits integer;
 best integer; points integer; earned_xp integer; rate integer; passed boolean; inserted integer;
 ticket_id uuid; total integer; answer jsonb;
 times integer[]:=array[60,65,70,80,90,100,110,120,150,165,180];
 limits integer[]:=array[7,6,6,5,5,4,4,3,2,1,0];
 rates integer[]:=array[65,70,75,80,84,87,90,93,96,98,100];
 threats integer[]:=array[12,14,16,20,24,28,32,36,48,56,64];
begin
 if payload is null or jsonb_typeof(payload)<>'object' or octet_length(payload::text)>16000 then raise exception 'Invalid request'; end if;
 if action='board' then
   b:=coalesce(payload->>'board','challenges');
   if b not in ('challenges','aram-easy-1','aram-easy-3','aram-easy-5','aram-hard-1','aram-hard-3','aram-hard-5') then raise exception 'Unknown board';end if;
   select coalesce(jsonb_agg(q),'[]') into answer from (
     select u.id,u.name,u.rank,u.xp,r.champion,r.score,r.tier,r.rate,r.best,r.seconds
     from reflex_private.records r join reflex_private.players u on u.id=r.player
     where r.board=b order by r.score desc,r.updated,r.player limit 50
   ) q;
   return jsonb_build_object('rows',answer,'achievements',(select coalesce(jsonb_object_agg(achievement,players),'{}') from reflex_private.community));
 end if;
 if token is null or token !~ '^[a-f0-9]{64}$' then raise exception 'Invalid player token';end if;
 h:=encode(sha256(convert_to(token,'UTF8')),'hex');
 n:=trim(coalesce(payload->>'name','Summoner'));
 if char_length(n)<1 or char_length(n)>24 or n ~ '[[:cntrl:]<>]' then raise exception 'Use a name from 1 to 24 characters';end if;
 if action='start' then
   s:=payload->'settings';c:=s->>'champion';b:=s->>'mode';
   if c is null or c not in ('Jinx','Vi','Ekko','Caitlyn','Jayce','Viktor','Riven','Ahri','Nidalee','Sylas','Yasuo','Ezreal') or b is null or b not in ('challenges','aram') then raise exception 'Invalid training selection';end if;
   t:=(s->>'tier')::integer;hp:=(s->>'hp')::integer;hard:=(s->>'hard')::boolean;
   if t is null or t not between 0 and 10 or hp is null or hp not in(1,3,5) or hard is null then raise exception 'Invalid settings';end if;
   s:=jsonb_build_object('champion',c,'mode',b,'tier',t,'hp',hp,'hard',hard);
   -- Bounded daily writes protect the free database; local gameplay still works.
   insert into reflex_private.budget values(current_date,1) on conflict(day) do update set starts=reflex_private.budget.starts+1 returning starts into total;
   if total>100000 then raise exception 'Global records daily capacity reached';end if;
   insert into reflex_private.players(token_hash,name) values(h,n) on conflict(token_hash) do nothing;
   select * into p from reflex_private.players where token_hash=h for update;
   if p.started>now()-interval '5 seconds' then raise exception 'Please wait before starting again';end if;
   ticket_id:=gen_random_uuid();
   update reflex_private.players set name=n,ticket=ticket_id,started=now(),settings=s,updated=now() where token_hash=h;
   return jsonb_build_object('ticket',ticket_id,'id',p.id,'rank',p.rank,'xp',p.xp);
 end if;
 select * into p from reflex_private.players where token_hash=h for update;
 if not found then return jsonb_build_object('registered',false);end if;
 if action='name' then
   update reflex_private.players set name=n where token_hash=h;
   return jsonb_build_object('id',p.id,'rank',p.rank,'xp',p.xp,'name',n);
 end if;
 if action<>'finish' then raise exception 'Unknown action';end if;
 ticket_id:=(payload->>'ticket')::uuid;
 if ticket_id=p.last_ticket then return jsonb_build_object('duplicate',true,'rank',p.rank,'xp',p.xp);end if;
 if ticket_id is null or p.ticket is null or ticket_id<>p.ticket or p.started<now()-interval '26 hours' then raise exception 'Run ticket expired';end if;
 r:=payload->'result';s:=p.settings;t:=(s->>'tier')::integer;c:=s->>'champion';
 secs:=(r->>'seconds')::numeric;dodges:=(r->>'dodged')::integer;hits:=(r->>'hits')::integer;best:=(r->>'best')::integer;earned_xp:=(r->>'xp')::integer;points:=(r->>'score')::integer;
 if secs is null or secs not between 0 and 86400 or secs>extract(epoch from(now()-p.started))+5 or dodges is null or dodges not between 0 and 100000 or dodges>secs*100+10 or hits is null or hits not between 0 and 100000 or best is null or best not between 0 and dodges or earned_xp is null or earned_xp not between 0 and dodges*30 or points is null or points not between 0 and 200000000 or points>secs*500+dodges*3000+10000 then raise exception 'Invalid run result';end if;
 rate:=case when dodges+hits>0 then floor(dodges*100.0/(dodges+hits)) else 0 end;
 passed:=s->>'mode'='challenges' and coalesce((r->>'passed')::boolean,false) and coalesce((r->>'completedLocations')::integer,0)=3 and secs>=times[t+1] and hits<=limits[t+1] and dodges+hits>=threats[t+1] and dodges*100>=rates[t+1]*(dodges+hits);
 b:=case when s->>'mode'='challenges' then 'challenges' else 'aram-'||case when (s->>'hard')::boolean then 'hard' else 'easy' end||'-'||(s->>'hp') end;
 if b='challenges' then points:=(t+1)*1000000+rate*1000+least(best,999)*10+least(points,9999);end if;
 if passed or b<>'challenges' and secs>=15 then
   insert into reflex_private.records(player,board,champion,score,tier,rate,best,seconds) values(p.id,b,c,points,t,rate,best,floor(secs))
   on conflict(player,board) do update set champion=excluded.champion,score=excluded.score,tier=excluded.tier,rate=excluded.rate,best=excluded.best,seconds=excluded.seconds,updated=now() where excluded.score>reflex_private.records.score;
 end if;
 if jsonb_typeof(r->'checkpoints')='array' and jsonb_array_length(r->'checkpoints')<=8 then
  for e in select value from jsonb_array_elements(r->'checkpoints') loop
   if coalesce((e->>'valid')::boolean,false) and (e->>'seconds')::numeric>=(case when b='challenges' then 19.9 else 29.9 end) and (e->>'seconds')::numeric<=secs+1 and (e->>'dodged')::integer between 3 and dodges and (e->>'totalDodged')::integer between 0 and dodges and (e->>'hits')::integer between 0 and hits and (e->>'totalHits')::integer between 0 and hits and (e->>'abilities')::integer>=0 and (e->>'summoners')::integer>=0 then
    if (e->>'summoners')::integer=0 then achievements:=array_append(achievements,'summoner-saver');end if;
    if (e->>'abilities')::integer=0 then achievements:=array_append(achievements,'spell-free');end if;
    if (e->>'summoners')::integer=0 and (e->>'abilities')::integer=0 then achievements:=array_append(achievements,'pure-footwork');end if;
    if (e->>'dodged')::integer>=6 and (e->>'hits')::integer=0 then achievements:=array_append(achievements,'untouchable');end if;
    if (e->>'dodged')::integer>=6 and (b='challenges' and t>=4 or b<>'challenges' and (s->>'hard')::boolean) then achievements:=array_append(achievements,'under-pressure');end if;
    if b<>'challenges' and (s->>'hard')::boolean and (s->>'hp')::integer=1 and (e->>'sequence')::integer>=3 and secs>=90 and dodges>=9 then achievements:=array_append(achievements,'one-heart');end if;
   end if;
  end loop;
 end if;
 if passed and t>=8 then achievements:=array_append(achievements,'master-footwork');end if;
 if passed and hits=0 and dodges>=12 then achievements:=array_append(achievements,'perfect-route');end if;
 foreach a in array achievements loop
  insert into reflex_private.earned values(p.id,a) on conflict do nothing;
  get diagnostics inserted=row_count;
  if inserted=1 then insert into reflex_private.community values(a,1) on conflict(achievement) do update set players=reflex_private.community.players+1;end if;
 end loop;
 update reflex_private.players set ticket=null,last_ticket=ticket_id,xp=reflex_private.players.xp+earned_xp,runs=runs+1,rank=greatest(rank,case when passed then least(t+1,10) else rank end),updated=now() where token_hash=h returning * into p;
 return jsonb_build_object('saved',true,'rank',p.rank,'xp',p.xp,'id',p.id);
end $$;
revoke all on function reflex_private.api(text,text,jsonb) from public;
grant usage on schema reflex_private to anon,authenticated;
grant execute on function reflex_private.api(text,text,jsonb) to anon,authenticated;
-- The public API uses invoker privileges, fixed search paths and validated inputs.
create function public.reflex_records(action text,token text default '',payload jsonb default '{}')
returns jsonb language sql security invoker set search_path=''
as $$select reflex_private.api(action,token,payload)$$;
revoke all on function public.reflex_records(text,text,jsonb) from public;
grant execute on function public.reflex_records(text,text,jsonb) to anon,authenticated;
commit;
