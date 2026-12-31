-- Lumen: Benih Fajar - skema Supabase.
-- Jalankan sekali di Supabase Dashboard -> SQL Editor -> New query -> Run.
--
-- Login memakai Supabase Auth (email + password). Username pemain dipetakan
-- menjadi email semu: username@lumen.game. Di Authentication -> Providers -> Email,
-- matikan "Confirm email" supaya daftar akun langsung bisa masuk.

create table if not exists public.saves (
  user_id uuid primary key references auth.users (id) on delete cascade,
  data jsonb not null default '{}'::jsonb,
  updated_at bigint not null default 0
);

alter table public.saves enable row level security;

drop policy if exists "saves_select_own" on public.saves;
drop policy if exists "saves_insert_own" on public.saves;
drop policy if exists "saves_update_own" on public.saves;

create policy "saves_select_own" on public.saves
  for select using (auth.uid() = user_id);

create policy "saves_insert_own" on public.saves
  for insert with check (auth.uid() = user_id);

create policy "saves_update_own" on public.saves
  for update using (auth.uid() = user_id) with check (auth.uid() = user_id);
