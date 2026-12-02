begin;
create table public.tiyu_teaching_snapshots (
  owner uuid primary key references auth.users(id) on delete cascade,
  revision bigint not null check (revision > 0),
  payload jsonb not null check (jsonb_typeof(payload) = 'object' and octet_length(payload::text) <= 4000000),
  updated_at timestamptz not null default now()
);
alter table public.tiyu_teaching_snapshots enable row level security;
revoke all on public.tiyu_teaching_snapshots from anon, authenticated;
grant select, insert, update on public.tiyu_teaching_snapshots to authenticated;
create policy own_read on public.tiyu_teaching_snapshots for select to authenticated using (owner = (select auth.uid()));
create policy own_insert on public.tiyu_teaching_snapshots for insert to authenticated with check (owner = (select auth.uid()));
create policy own_update on public.tiyu_teaching_snapshots for update to authenticated using (owner = (select auth.uid())) with check (owner = (select auth.uid()));
create function public.tiyu_save_teaching_snapshot(expected_revision bigint, snapshot jsonb)
returns bigint language plpgsql security invoker set search_path = '' as $$
declare
  account uuid := auth.uid();
  result bigint;
begin
  if account is null then raise exception 'authentication required'; end if;
  if expected_revision = 0 then
    insert into public.tiyu_teaching_snapshots(owner, revision, payload)
    values(account, 1, snapshot)
    on conflict(owner) do nothing
    returning revision into result;
  else
    update public.tiyu_teaching_snapshots set revision = revision + 1, payload = snapshot, updated_at = now()
    where owner = account and revision = expected_revision returning revision into result;
  end if;
  if result is null then raise exception using errcode = '40001', message = 'snapshot conflict'; end if;
  return result;
end;
$$;
revoke all on function public.tiyu_save_teaching_snapshot(bigint,jsonb) from public, anon;
grant execute on function public.tiyu_save_teaching_snapshot(bigint,jsonb) to authenticated;
commit;
