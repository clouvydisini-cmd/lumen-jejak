# Lumen: Jejak Terakhir

Game cerita 3D orang pertama untuk Android, ditulis dengan Rust. Kota Lumen sudah padam empat puluh hari. Kamu Penjaga terakhir yang bangun di gerbang kota. Ikuti suara LUMEN, kumpulkan empat percikan kenangan di gerbang, lorong, taman bintang, dan menara, lalu nyalakan menara itu kembali. Satu perjalanan sekitar 10 menit.

[![Build Android APK](https://github.com/clouvydisini-cmd/lumen-jejak/actions/workflows/android.yml/badge.svg)](https://github.com/clouvydisini-cmd/lumen-jejak/actions/workflows/android.yml)
[**Unduh APK terbaru**](https://github.com/clouvydisini-cmd/lumen-jejak/releases/latest/download/LumenJejak.apk)

## Cara main

- Kamu melihat dari mata orang pertama. Jelajahi empat zona: **GERBANG**, **LORONG CAHAYA**, **TAMAN BINTANG**, dan **MENARA**.
- Setiap percikan yang diambil membuka satu gerbang dan menampilkan satu kenangan penduduk kota.
- Setelah empat percikan terkumpul, nyalakan menara di ujung taman. Cerita berakhir dengan sinematik dan epilog.
- Tujuan saat ini selalu tampil di kiri atas layar. Subtitle muncul di bawah; ketuk layar atau tekan `E` untuk melewatinya.

## Kontrol

**Android**

- Setengah kiri layar: joystick gerak (muncul di tempat kamu menyentuh). Dorong penuh untuk berlari.
- Setengah kanan layar: geser untuk melihat sekeliling.
- Tombol belah ketupat di kanan bawah: ambil percikan atau nyalakan menara saat muncul.
- Tombol `II` di kanan atas: jeda.

**Desktop (untuk uji coba)**

- `W A S D` atau panah: gerak. `Shift`: lari.
- Mouse: lihat sekeliling (kursor terkunci saat bermain).
- `E`, `Space`, atau `Enter`: ambil, lanjut, lewati subtitle.
- `Esc`: jeda.

## Tampilan

- Dunia 3D prosedural: lantai kotak-kotak, dinding dan pilar dengan garis neon, gerbang berpalang cahaya, lorong beratap dengan berkas cahaya, taman dengan kolam bintang dan kristal mengapung, serta menara dengan cincin berputar.
- Langit malam bergradasi dengan bintang berkelip dan planet bercincin; siluet kota dengan jendela menyala di kejauhan.
- Pendar lampu, hujan, debu cahaya, kabut, dan vignette. Semua digambar dengan Rust tanpa berkas model atau tekstur.
- Cerita disampaikan lewat subtitle bergaya terminal dan panel kenangan.

## Struktur proyek

| Berkas | Isi |
| --- | --- |
| `src/story.rs` | Naskah cerita: intro, kenangan, baris per zona, epilog. |
| `src/world.rs` | Peta zona, tabrakan kotak, gerbang, fokus interaksi, kemajuan cerita. |
| `src/mesh.rs` | Pembuat mesh 3D prosedural dan cahaya lampu yang dipanggang ke vertex. |
| `src/build.rs` | Membangun seluruh dunia: lantai, dinding, neon, lampu, kolam, siluet kota. |
| `src/render.rs` | Kamera 3D, gambar dunia, gerbang, percikan, menara, dan pendar lampu. |
| `src/fx.rs` | Langit, bintang, planet, hujan, debu, kabut, dan vignette. |
| `src/gl_raw.rs` | Membersihkan depth buffer lewat GL sebelum menggambar 3D. |
| `src/player.rs` | Gerak orang pertama, lihat, ayunan kepala, tabrakan. |
| `src/input.rs` | Joystick sentuh, geser untuk lihat, keyboard dan mouse. |
| `src/ui.rs` | Font, tombol, HUD, subtitle, panel kenangan, jeda, epilog. |
| `src/app.rs` | Alur layar: judul, jelajah, kenangan, jeda, sinematik akhir. |
| `scripts/prepare-assets.py` | Mengunduh font Rajdhani (OFL 1.1) dan membuat ikon launcher secara prosedural. |

## Build

### Otomatis lewat GitHub Actions

Workflow [`.github/workflows/android.yml`](.github/workflows/android.yml) berjalan setiap push ke `main` atau lewat `workflow_dispatch`. Workflow ini:

1. Menyiapkan aset lewat `scripts/prepare-assets.py` (unduh font Rajdhani, buat ikon launcher).
2. Menjalankan 10 unit test (`cargo test --lib`): zona, tabrakan, gerbang, fokus, kemajuan cerita, naskah, dan mesh.
3. Membangun APK release dengan `cargo-quad-apk`.
4. Memeriksa tanda tangan, `zipalign` 16 KiB, nama paket, label, activity, dan kedua ABI (`arm64-v8a`, `x86_64`).
5. Mengunggah APK sebagai artifact `LumenJejak-APK`.
6. Memperbarui rilis `apk-latest` agar APK bisa diunduh langsung dari HP.

APK memakai debug keystore dari `cargo-quad-apk`. Untuk rilis Play Store, siapkan keystore sendiri.

### Lokal (desktop)

Font dan ikon launcher bersifat biner, jadi tidak disimpan di repo. Siapkan sekali dengan:

```sh
python3 scripts/prepare-assets.py   # butuh Pillow untuk membuat ikon
cargo run                           # main di desktop untuk uji cepat
cargo test --lib                    # 10 tes logika dunia, cerita, dan mesh
```

### Lokal (Android)

Kebutuhan:

- Rust 1.95.0 (dipilih otomatis oleh `rust-toolchain.toml`) dengan target `aarch64-linux-android` dan `x86_64-linux-android`.
- Android SDK 35 dengan build-tools 35.0.0, NDK `28.2.13676358`, dan JDK 17.
- `cargo-quad-apk` dari fork yang cocok dengan Rust 1.95:

```sh
rustup target add aarch64-linux-android x86_64-linux-android
cargo +1.95.0 install --git https://github.com/hoklims/cargo-quad-apk \
  --rev bdb61325ce1aecf09ed8969690f53c86c846c118 --locked cargo-quad-apk

export ANDROID_HOME=/path/ke/android-sdk
export NDK_HOME="$ANDROID_HOME/ndk/28.2.13676358"
cargo quad-apk build --release
# hasil: target/android-artifacts/release/apk/*.apk
```

## Teknologi

- [macroquad](https://github.com/not-fl3/macroquad) 0.4.16 untuk jendela, input, gambar 2D/3D, dan teks.
- Dunia 3D dibuat dari segitiga berwarna: tidak ada berkas model, tekstur, atau engine eksternal.
- APK tidak meminta izin apa pun. Tidak perlu internet, akun, atau server.
