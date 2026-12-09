<div align="right">

[English](README.md) · **Bahasa Indonesia**

</div>

# Kosta: pengelolaan kos dan sewa yang rapi untuk pemilik dan penghuni

[![Flutter](https://img.shields.io/badge/Flutter-02569B?style=flat-square&logo=flutter&logoColor=white)](#tech-stack)
[![Rust](https://img.shields.io/badge/Rust-000000?style=flat-square&logo=rust&logoColor=white)](#tech-stack)
[![PostgreSQL](https://img.shields.io/badge/PostgreSQL-4169E1?style=flat-square&logo=postgresql&logoColor=white)](#tech-stack)
[![WhatsApp](https://img.shields.io/badge/WhatsApp-25D366?style=flat-square&logo=whatsapp&logoColor=white)](#tech-stack)

Kosta mengelola satu usaha kos atau sewa: status kamar, kontrak digital, tagihan bulanan dengan denda dan deposit, meteran listrik dan air, tiket perbaikan, pengumuman, calon penghuni dengan jadwal survei, dan okupansi. Pengelola mengisi kamar dan tarif. Calon penghuni melihat listing, menjadwalkan survei, dan menandatangani kontrak digital. Tiap bulan sistem menerbitkan tagihan, mengingatkan, dan menghitung denda. Penghuni membayar, mengirim foto meteran, dan melaporkan kerusakan dari ponsel.

**Bentuk produk:** API Rust, aplikasi Flutter untuk penghuni (Android dan iOS), dasbor Flutter Web untuk pengelola, dan listing publik yang dirender di server agar terbaca mesin pencari.

## Daftar isi

- [Latar belakang](#latar-belakang)
- [Peran dan hak akses](#peran-dan-hak-akses)
- [Fitur](#fitur)
- [Manfaat](#manfaat)
- [Referensi desain](#referensi-desain)
- [Arsitektur](#arsitektur)
- [Tech stack](#tech-stack)
- [Model data](#model-data)
- [Alur utama](#alur-utama)
- [Keamanan dan keandalan](#keamanan-dan-keandalan)
- [Pengujian](#pengujian)
- [Fase pengembangan](#fase-pengembangan)
- [Penyesuaian](#penyesuaian)
- [Status](#status)
- [Memulai](#memulai)
- [Penulis](#penulis)

## Latar belakang

Tagihan ditagih satu per satu lewat chat, dan penghuni lupa atau menunda. Kontrak ditulis tangan, tak ada yang yakin deposit dipotong untuk apa, dan meteran listrik dicatat tanpa bukti. Keluhan kerusakan hilang di grup chat, kamar kosong tidak cepat terisi, dan pemilik tidak tahu angka okupansi sebenarnya.

Satu kamar kosong sebulan adalah pendapatan yang hilang. Listing yang selalu terbaru, survei terjadwal, dan tagihan otomatis memperpendek kekosongan dan mengurangi tunggakan. Bukti meteran dan deposit yang transparan mengurangi sengketa.

## Peran dan hak akses

Satu pemesan per instalasi, bukan multi-tenant. Peran adalah kontrol akses di dalam satu usaha sewa dan ditegakkan di server. Menyembunyikan menu di aplikasi tidak pernah menjadi kontrolnya.

| Peran | Siapa | Boleh | Tidak boleh |
| --- | --- | --- | --- |
| **Pemilik** | Pemilik properti | Semuanya: kamar dan tarif, kebijakan denda dan deposit, templat kontrak, pengguna, pembebasan di atas batas, pengembalian deposit, laporan, cadangan, pengaturan | Menghapus log audit, mengubah kontrak yang sudah ditandatangani |
| **Pengelola** | Orang yang menjalankan properti sehari-hari | Mengelola kamar, calon penghuni dan survei, membuat kontrak, memverifikasi bacaan meteran, menerbitkan dan menyesuaikan tagihan, membebaskan denda dalam batas, menangani tiket, mengirim pengumuman, menjalankan inspeksi keluar dan mengusulkan potongan deposit | Mengubah kebijakan denda atau deposit, mengembalikan deposit sendirian, mengelola pengguna, menghapus pembayaran |
| **Staf lapangan** | Penjaga atau teknisi | Melihat tiket yang ditugaskan dan kamar terkait, memperbarui status tiket dengan foto, memotret meteran mewakili penghuni, mengisi daftar periksa inspeksi keluar | Melihat tagihan, deposit, kontrak, atau data identitas penghuni |
| **Penghuni** | Penyewa dengan kontrak aktif | Melihat dan membayar tagihan sendiri, menandatangani kontrak sendiri, mengirim foto meteran, membuka dan mengonfirmasi tiket, membaca pengumuman, memberi pemberitahuan keluar | Melihat data penghuni lain, tagihan kamar lain, atau daftar lengkap penyewa |
| **Calon penghuni** (tanpa login) | Orang yang melihat listing | Melihat kamar kosong, meminta survei, mengirim minat, membayar biaya pemesanan | Melihat kamar terisi, data penghuni, atau alamat lengkap sebelum survei dijadwalkan |

Tindakan sensitif (pembebasan denda, potongan deposit, penyesuaian tagihan, koreksi meteran, input pembayaran manual, perubahan kontrak) wajib disertai alasan, dibatasi per peran, dan masuk log audit dengan siapa, apa, mengapa, dan kapan.

## Fitur

**Kamar dan listing**
- Kamar dengan tipe, fasilitas, tarif, foto, dan status: kosong, dipesan, terisi, perbaikan; satu kamar hanya punya satu kontrak aktif, ditegakkan di database.
- Listing publik hanya menampilkan kamar kosong dan yang segera kosong; alamat lengkap baru muncul setelah survei dijadwalkan.
- Kamar bisa ditandai "segera kosong" begitu penghuni memberi pemberitahuan, lengkap dengan tanggal tersedia.
- Rumah sewa (satu rumah utuh) memakai model yang sama dengan satu unit.
- Kamar dalam perbaikan disembunyikan dari listing dan tidak bisa dipesan; alasan dan perkiraan tanggal terlihat oleh staf.
- Halaman listing dirender di server dengan URL bersih, judul, dan data terstruktur, dan tetap jalan di koneksi ponsel yang lambat.

**Calon penghuni dan survei**
- Formulir minat dengan tanggal masuk yang diinginkan; permintaan survei memilih slot dari jadwal pengelola.
- Slot survei tidak bisa dipesan ganda; survei yang tidak didatangi ditandai dan tidak menahan kamar.
- Memesan kamar dengan biaya pemesanan yang ditahan terbatas waktu; setelah batas, kamar dilepas dan dananya ditangani menurut kebijakan (hangus, dikreditkan ke tagihan pertama, atau dikembalikan).
- Hanya satu biaya pemesanan yang bisa menahan sebuah kamar pada satu waktu, sehingga dua calon tidak bisa memesan kamar terakhir bersamaan.
- Alur calon penghuni: berminat, survei, biaya pemesanan, kontrak, masuk; calon yang macet memicu pengingat ke pengelola, bukan pesan otomatis ke calon.

**Kontrak digital**
- Kontrak dari templat dengan penghuni, kamar, tarif, durasi, deposit, dan tata tertib; versi bertanda tangan disimpan sebagai PDF dengan hash isi.
- Tanda tangan elektronik sederhana di ponsel, dengan penanda tangan, waktu, dan perangkat dicatat; kontrak baru aktif setelah deposit dan tagihan pertama dibayar.
- Kontrak yang sudah ditandatangani tidak bisa diubah; perpanjangan, perubahan tarif, dan pindah kamar membuat kontrak baru yang tertaut ke yang lama.
- Pemberitahuan keluar dengan masa minimum; keluar lebih awal menerapkan aturan deposit, dan pemberitahuan yang terlambat memperpanjang masa yang ditagih.
- Penghuni bersama (misalnya pasangan) dalam satu kontrak, dengan satu orang penanggung pembayaran.

**Tagihan, denda, dan deposit**
- Tagihan bulanan terbit otomatis pada tanggal jatuh tempo kontrak; sewa bulan pertama diprorata untuk masuk di tengah bulan dan bulan terakhir untuk keluar di tengah bulan.
- Komponen tambahan: listrik dan air dari meteran, parkir, laundry; tiap komponen ditampilkan terpisah.
- Denda keterlambatan harian dengan batas maksimum dan masa tenggang; pengelola bisa membebaskan denda dengan alasan tercatat, dalam batas tertentu.
- Pembayaran lewat transfer atau QRIS dengan verifikasi otomatis yang idempoten; pembayaran sebagian dialokasikan ke tagihan tertua dan kelebihan bayar disimpan sebagai saldo yang dipakai pada tagihan berikutnya.
- Deposit ditahan terpisah dan tidak pernah bercampur ke pendapatan; saat keluar, potongan dirinci (kerusakan, tunggakan) dengan foto bukti, pemilik menyetujui, dan sisanya dikembalikan.
- Tagihan tidak pernah diubah setelah dibayar; kekeliruan diperbaiki dengan entri penyesuaian yang tampak di riwayat penghuni.
- Pengingat sebelum dan sesudah jatuh tempo lewat adaptor WhatsApp, dengan templat dan catatan.

**Meteran listrik dan air**
- Penghuni memotret meteran tiap periode; pengelola memverifikasi atau mengoreksi dengan alasan, dan foto tetap melekat pada bacaan.
- Bacaan tidak boleh lebih rendah dari sebelumnya kecuali penggantian meteran dicatat dengan nilai awal baru.
- Bacaan yang terlambat memakai perkiraan dari rata-rata dan dikoreksi pada periode berikutnya tanpa penagihan ganda.
- Meteran bersama dibagi antar kamar dengan aturan yang dinyatakan (rata, atau menurut jumlah penghuni) dan ditampilkan ke penghuni.
- Integrasi meteran IoT opsional lewat adaptor; tanpa itu alur foto berjalan penuh.

**Tiket perbaikan dan pengumuman**
- Tiket dengan kategori, foto, dan prioritas; status dilaporkan, dijadwalkan, dikerjakan, selesai, dikonfirmasi penghuni.
- Tiket mendesak (kebocoran air, listrik mati) langsung ditandai ke pengelola; tiket yang tidak dikonfirmasi dalam batas hari menutup otomatis, dan penghuni bisa membukanya kembali sekali.
- Biaya perbaikan akibat penghuni bisa ditagihkan dengan bukti dan kesempatan penghuni menanggapi.
- Pengumuman ke semua penghuni atau per lantai, dengan tanda sudah dibaca dan push; pengumuman penting mewajibkan konfirmasi.

**Okupansi dan laporan**
- Okupansi per bulan, rata-rata hari kosong, umur tunggakan, pendapatan terhadap target, dan biaya perbaikan.
- Perkiraan kekosongan 60 hari dari tanggal akhir kontrak dan pemberitahuan keluar.
- Ekspor CSV dan PDF; laporan bulanan untuk pemilik.

**Administrasi**
- Data identitas penghuni seminimal mungkin, kolom sensitif dienkripsi, dan foto KTP (bila diminta) tidak pernah menjadi bagian listing.
- Templat pesan dengan catatan setiap pesan terkirim.
- Log audit yang tidak bisa diubah, disaring per pengguna, tindakan, dan tanggal; cadangan harian terenkripsi dengan pemulihan yang terdokumentasi.

## Manfaat

**Bagi pemilik:** kamar cepat terisi, tagihan tepat waktu, deposit dan meteran tanpa sengketa, dan angka okupansi yang nyata.

**Bagi penghuni:** tagihan dan kontrak jelas di ponsel, perbaikan terlacak, dan pembayaran tanpa bukti manual.

## Referensi desain

Dua gambar. Pertama `../../refrensi-design/web/landing-numba-kost-finder.png` untuk halaman listing: header ungu tua dengan judul putih besar, foto kamar berbingkai di kanan, bilah cari mengambang (Location, Kost Type, Price Range) dengan tombol oranye; kartu kos dengan foto, nama, lokasi, ikon fasilitas, dan harga bulanan; bagian kota favorit, testimoni, dan ajakan mengunduh aplikasi; aksen oranye pada tombol. Kedua `../../refrensi-design/web/dashboard/dashboard-shakuro-crm-contacts.png` untuk dasbor pengelola: sidebar abu muda dengan menu berkelompok, deretan angka ringkasan dengan sparkline di atas, tabel baris rapat dengan lencana status berwarna (Active, New, VIP), kartu detail yang muncul dari satu baris, dan tombol hitam untuk aksi utama. Yang dipinjam: bilah cari, kartu kamar, dan palet ungu-oranye pada listing, serta tabel penghuni dengan lencana status dan kartu detail pada dasbor.

## Arsitektur

```mermaid
flowchart LR
    A["Listing publik<br/>Axum SSR"] --> D["API Axum"]
    B["Aplikasi Flutter penghuni"] --> D
    C["Flutter Web pengelola"] --> D
    D --> E[("PostgreSQL")]
    D --> F["Antrean tugas"] --> G["Adaptor QRIS, WhatsApp, IoT"]
    D --> H["Penyimpanan objek<br/>foto, PDF"]
```

## Tech stack

Penghuni memakai campuran ponsel Android dan iOS, pengelola bekerja di laptop, dan calon penghuni datang dari mesin pencari lewat jaringan seluler. Beban kecil, tetapi tagihan dan uang harus akurat.

| Lapisan | Teknologi | Alasan |
| --- | --- | --- |
| Aplikasi penghuni | Flutter | Satu basis kode untuk Android dan iOS; kamera dan push untuk foto meteran dan tiket. |
| Dasbor pengelola | Flutter Web | Berbagi model dan komponen dengan aplikasi penghuni; tabel dan formulir sudah cukup. |
| Halaman listing publik | Render sisi server dari Axum dengan templat | Terbuka cepat dan diindeks mesin pencari tanpa mengirim aplikasi penuh. |
| Backend | Rust dengan Axum | Aman memori dan hemat di VPS kecil; hitungan tagihan dan denda bertipe kuat. |
| Database | PostgreSQL, satu database per pemesan | Transaksi untuk tagihan, deposit, dan saldo. Bukan multi-tenant. |
| Job terjadwal | Antrean berbasis PostgreSQL | Penerbitan tagihan, denda harian, dan pengingat tanpa Redis. |
| Berkas | Penyimpanan objek kompatibel S3 | Foto kamar, meteran, dan PDF kontrak. |
| Integrasi | QRIS, WhatsApp, dan meteran IoT lewat adaptor | Bisa dimatikan lewat konfigurasi. |

## Model data

Kamar, TipeKamar, Fasilitas, Foto, CalonPenghuni, Survei, BiayaPemesanan, Penghuni, Kontrak, VersiKontrak, TandaTangan, Deposit, EntriDeposit, Tagihan, KomponenTagihan, Penyesuaian, Pembayaran, Denda, Meteran, BacaanMeteran, Tiket, PeristiwaTiket, Pengumuman, PengumumanDibaca, TemplatPesan, LogPesan, LogAudit.

## Alur utama

- **Calon penghuni:** berminat, survei, biaya pemesanan, kontrak ditandatangani, deposit dan tagihan pertama dibayar, penghuni aktif. Cabang gagal: biaya pemesanan hangus, survei tidak didatangi, kontrak ditolak.
- **Tagihan:** terbit, terkirim, lunas, dengan cabang `terlambat` (denda), `sebagian`, dan `dibebaskan`; penerbitan idempoten per kontrak dan periode.
- **Keluar:** pemberitahuan, inspeksi, potongan deposit diusulkan, persetujuan pemilik, dikembalikan, kamar kosong.
- **Meteran:** foto dikirim, diverifikasi atau dikoreksi, ditagih pada tagihan berikutnya; bacaan terlambat diperkirakan lalu diselesaikan kemudian.
- **Tiket:** dilaporkan, dijadwalkan, dikerjakan, selesai, dikonfirmasi; tiket yang tidak dikonfirmasi menutup otomatis setelah batas.
- **Callback pembayaran:** diterima, tanda tangan diverifikasi, dicocokkan ke tagihan, diterapkan; callback ganda diakui dan diabaikan.

## Keamanan dan keandalan

- Hak akses per peran diperiksa di server; penghuni tidak bisa membaca tagihan atau kontrak penghuni lain.
- Kontrak yang ditandatangani tidak bisa diubah; perubahan membuat versi baru dengan jejak dan hash isi.
- Callback pembayaran diverifikasi dan idempoten; penerbitan tagihan idempoten per kontrak dan periode; uang disimpan sebagai bilangan bulat rupiah.
- Satu kamar hanya punya satu kontrak aktif dan satu tahanan pemesanan aktif, ditegakkan oleh batasan database, bukan hanya oleh kode.
- Data identitas penghuni seminimal mungkin, kolom sensitif dienkripsi, dan foto KTP (bila diminta) bukan bagian listing.
- Halaman listing publik dibatasi lajunya dan tidak membuka data penghuni.
- Cadangan harian PostgreSQL terenkripsi dengan uji pemulihan.

## Pengujian

- Tes unit prorata sewa, denda bermaksimum, saldo kelebihan bayar, pembagian meteran bersama, dan potongan deposit.
- Tes konkurensi dua calon yang memesan kamar terakhir dan tagihan yang terbit dua kali.
- Tes berbasis properti untuk bacaan meteran dan untuk invarian bahwa pembayaran yang dialokasikan tidak pernah melebihi yang dibayar.
- Alur dari survei sampai keluar, termasuk setiap cabang gagal.
- Tes callback pembayaran ganda dan palsu.
- Tes hak akses setiap peran terhadap setiap endpoint sensitif, termasuk penghuni yang mencoba membaca tagihan penghuni lain.
- Tampilan listing di jaringan lambat dan tanpa JavaScript.

## Fase pengembangan

1. Kamar, penghuni, kontrak, dan tagihan bulanan dengan pembayaran.
2. Listing publik, calon penghuni, survei, dan biaya pemesanan.
3. Meteran, tiket perbaikan, pengumuman, dan push.
4. Kontrak digital penuh, deposit keluar, okupansi, dan integrasi IoT opsional.

## Penyesuaian

Nama usaha, logo, warna, tipe kamar, fasilitas, tarif, tanggal jatuh tempo, aturan denda, kebijakan deposit, templat kontrak, dan templat pesan, lewat konfigurasi. Satu pemesan per instalasi, bukan multi-tenant; pemilik dengan beberapa properti terpisah adalah pertanyaan terbuka.

## Status

Kerangka proyek sudah terpasang dan teruji: API Rust Axum (`backend/`, dengan endpoint kesehatan) yang berhasil dibangun dengan `cargo build`, lulus `cargo test`, dan bersih di `cargo clippy`, aplikasi Flutter penghuni (`resident/`), dan dasbor Flutter Web pengelola (`manager/`, yang berhasil dibangun), semuanya dengan tes awal yang lulus dan CI. Skema database, antrean tugas, listing yang dirender di server, penyimpanan objek, dan semua adaptor belum diimplementasikan, dan belum ada satu pun fitur di atas. APK Android belum dibangun karena Android SDK tidak tersedia saat kerangka dibuat.

## Memulai

### Prasyarat

- Rust stabil dengan `cargo` (edisi 2024 butuh 1.85+; diuji dengan 1.100)
- Flutter 3.44+ (stable)
- PostgreSQL 17+ (belum dibutuhkan kerangka)

### 1. Backend (API)

```bash
cd backend
cargo test
cargo run                    # http://localhost:8080  (cek kesehatan: /healthz)
```

Konfigurasi dibaca dari variabel lingkungan; lihat `.env.example`.

### 2. Aplikasi penghuni

```bash
cd resident
flutter pub get
flutter run                  # butuh perangkat atau emulator yang terhubung
```

### 3. Dasbor pengelola (web)

```bash
cd manager
flutter pub get
flutter run -d chrome
```

### Tes

```bash
cd backend && cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test
cd resident && flutter analyze && flutter test
cd manager && flutter analyze && flutter test && flutter build web
```

### Penerapan

Kontainerisasi dibuat manual di VPS dan bukan bagian repositori ini.

## Penulis

**Rizky Eka Haryadi**  
[GitHub](https://github.com/Rizky28eka) · [LinkedIn](https://www.linkedin.com/in/rizky28eka/) · [Portfolio](https://heyeka.io)
