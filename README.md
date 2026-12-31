# Lumen: Benih Fajar

RPG survival-fantasy 3D orang pertama untuk Android. Dunia terbuka tanpa batas yang
dibangkitkan dari seed (mirip Minecraft), cerita inti singkat yang bebas diikuti atau
diabaikan, plus co-op listen server ala mabar Bedrock.

Dibuat dengan Rust + macroquad. Tanpa tekstur atau model jadi: semua mesh, langit,
bayangan, dan cahaya dibangkitkan dari kode.

## Cerita inti (singkat, tidak memaksa)

1. **Mulai** - kau bangun di altar tua. Lumen meminta tiga Serpihan Fajar.
2. **Bebas** - jelajah, berburu, panen, kerajinan, bangun api unggun, cari serpihan
   sesuai urutan yang kau mau.
3. **Akhir** - bawa tiga serpihan ke Menara Fajar, nyalakan, lihat fajar terbit,
   lalu tetap bebas menjelajah setelah tamat.

Tidak ada yang memaksa. Kau boleh keluar dari alur dan hidup di hutan selamanya.

## Dunia dari seed

- Seed sama = dunia sama (tinggi tanah, danau, hutan, lokasi serpihan, menara).
- Seed berbeda bisa memberi **suasana dunia** lain: Fajar Terbenam, Kabut Biru,
  Malam Bintang, atau Tanah Embun. Palet langit, cuaca, warna tanah, kepadatan hutan,
  dan bentuk perbukitan ikut berubah.
- Ada 3 **varian cerita** (nama serpihan dan dialog berbeda, alur tetap sama).

## Survival dan RPG

- Nyawa, kenyang, stamina, level, dan XP.
- Kumpulkan kayu, serat, batu, beri, kristal dengan memakai benda di dunia.
- Kerajinan: Obor, Bilah Fajar (senjata lebih kuat), Ramuan, Daging Bakar, Api Unggun
  (titik pulih dan titik bangkit).
- Makhluk: Rusa Fajar (jinak, berburu untuk daging) dan Bayang Kelaparan (menyerang
  saat malam, terbakar saat siang, menjatuhkan kristal).
- Siklus siang-malam 5 menit, kabut, hujan tipis, kunang-kunang, awan, bintang.

## Tampilan

Langit bergradasi dinamis, matahari/bulan, awan, siluet gunung, air transparan,
kristal bercahaya, api berkedip, pendar lampu 2D yang diproyeksikan, kabut jarak,
dan bayangan tanah yang mengarah menjauhi matahari. Cahaya siang/senja/malam
dipanggang ke mesh tiap chunk (low-poly, tanpa tekstur) supaya tetap ringan di HP.

## Kontrol

- **Android**: joystick kiri bawah (selalu terlihat; dorong penuh = lari), geser
  setengah kanan untuk melihat, tombol kanan bawah: PAKAI, SERANG, LOMPAT, TAS,
  MAKAN, dan jeda kanan atas.
- **Desktop**: WASD/panah, Shift lari, mouse lihat, E pakai, F serang, Spasi lompat,
  I/Tab tas, Esc jeda.

## Login (Supabase)

- Masuk/daftar dengan username + password. Username dipetakan ke `username@lumen.game`
  di Supabase Auth; simpanan awan (posisi, tas, cerita) di tabel `saves`.
- Tanpa konfigurasi Supabase, game tetap jalan dengan **mode lokal** (akun sementara
  tanpa simpanan awan).
- Langkah aktifkan:
  1. Buat proyek di supabase.com, jalankan `supabase/schema.sql` di SQL Editor.
  2. Authentication -> Providers -> Email: matikan "Confirm email".
  3. Ambil Project URL dan anon key (Settings -> API).
  4. Di GitHub repo ini: Settings -> Secrets and variables -> Actions -> **Variables**:
     `SUPABASE_URL`, `SUPABASE_ANON_KEY`, `LUMEN_RELAY_URL` (opsional).
  5. Jalankan ulang workflow. Nilai itu ditanam saat build APK.

## Co-op (listen server)

- Satu pemain menekan **HOST CO-OP (ROOM)**. HP host menjadi server; dunia berjalan
  di sana. Kode room 4 huruf tampil di menu dan HUD.
- **Satu Wi-Fi**: teman pilih **GABUNG ROOM TEMAN**, room muncul otomatis (UDP
  broadcast port 45455), atau isi IP:PORT host (port 45454).
- **Lintas internet**: host tautan relay kecil di `relay/server.js` ke Replit
  (Node.js, tanpa dependensi). Isi URL publiknya ke `LUMEN_RELAY_URL` saat build.
  Replit hanya meneruskan pesan; ia bukan server game. Supabase tetap untuk akun.
- Pemain lain tampil sebagai pengembara dengan nama dan lampion. Posisi, arah, dan
  waktu dunia disinkronkan. Properti yang dipanen dan makhluk dihitung lokal di
  tiap HP (belum disinkronkan), jadi anggap sebagai co-op santai.

## Build

CI (`.github/workflows/android.yml`) membangun APK di GitHub Actions setiap push ke
`main` dan menerbitkannya di rilis `apk-latest`: unduh `LumenBenihFajar.apk`
(Android 8.0+, arm64-v8a dan x86_64).

Lokal (Linux dengan NDK r28 + cargo-quad-apk):

```bash
python3 scripts/prepare-assets.py     # unduh font + ikon (butuh Pillow)
export SUPABASE_URL=... SUPABASE_ANON_KEY=... LUMEN_RELAY_URL=...   # opsional
cargo test --lib
cargo quad-apk build --release
```

Desktop untuk mencoba cepat: `cargo run --release` (butuh X11/OpenGL).

## Struktur

- `src/noise.rs`, `src/world.rs` - derau, tinggi tanah, bioma, suasana, properti chunk, situs cerita.
- `src/items.rs`, `src/story.rs` - item, resep, statistik survival, naskah cerita.
- `src/auth.rs`, `src/relay.rs`, `src/net.rs` - Supabase REST, relay HTTP, protokol UDP/relay.
- `src/mesh.rs` + `src/mesh/` - builder ber-cahaya terpanggang, terrain, properti, bangunan, aktor.
- `src/render.rs`, `src/fx.rs`, `src/player.rs`, `src/input.rs` - kamera, langit, efek, pemain, input.
- `src/ui.rs` + `src/ui/` - login, menu, gabung room, HUD, joystick, tas, dialog, epilog.
- `src/app.rs` + `src/app/` - state game, alur layar, gameplay, jaringan, gambar.
- `relay/server.js` - relay Node.js untuk Replit. `supabase/schema.sql` - tabel simpanan.
