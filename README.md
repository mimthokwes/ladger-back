# 🏛️ Ladger Backend API

Backend RESTful API server untuk platform **Ladger — Personal Wealth & Life Assistant**, dibangun menggunakan **Node.js, Express.js (v5), TypeScript, Prisma ORM, Redis, dan Yahoo Finance API**.

---

## 🚀 Fitur Utama & Modul Sistem

### 1. 🔐 Autentikasi & Otorisasi (`/api/auth`)
* Autentikasi berbasis **JWT (JSON Web Token)** yang disimpan secara aman di **HTTP-Only Cookie** (`token-ledger`).
* Hashing password dengan **Bcrypt**.
* Middleware proteksi rute (`authenticate`) dan otorisasi role pengguna (`requireAdmin`).
* Endpoint pemeriksaan profil sesi aktif (`/api/auth/me`).

### 2. 💰 Wealth Management (`/api/wealth`)
* **Kategori Aset & Liabilitas**: Pengelolaan kas, tabungan bank, investasi, properti, piutang, dan utang.
* **Perhitungan Net Worth Real-time**: Kalkulasi otomatis total aset bersih (`Total Aset - Total Liabilitas`).
* **High-Performance Caching**: Menggunakan **Redis** (`ioredis`) untuk *caching* kategori kekayaan dengan strategi *invalidation on mutation*.
* **Automated Monthly Snapshots**: Cron job terjadwal (`node-cron`) pada akhir bulan untuk merekam *historical net worth* secara otomatis.

### 3. 📈 Portofolio Investasi & Transaksi (`/api/investment`)
* **Multi-Asset Instrument Support**: Mendukung Saham Indonesia (IDX), Saham Global (US), Cryptocurrency, Reksadana, dan Komoditas Emas.
* **Integrasi Yahoo Finance**: Pengambilan harga pasar *real-time* via `yahoo-finance2` untuk valuasi portofolio otomatis.
* **Manajemen Transaksi (Buy/Sell)**: Pencatatan histori pembelian/penjualan dengan *average buy price*, kalkulasi *gain/loss*, dan *portfolio weight*.

### 4. 💱 Live Market & Currency (`/api/currency`)
* **Unified Asset Search**: Pencarian cepat instrumen pasar (Saham IDX, Saham US, Kripto, Forex USD/IDR, Emas).
* **Live Market Ticker**: Streaming harga pasar terkini dan pergerakan persentase harian.

### 5. 📁 Digital Document Vault (`/api/documents`)
* **Enkripsi File di Sisi Server (AES-256-GCM At-Rest Encryption)**: Seluruh berkas yang diunggah otomatis dienkripsi sebelum disimpan ke disk fisik, dan hanya didekripsi secara *real-time* saat diunduh oleh pemilik akun yang sah.
* **Multer File Storage**: Pengelolaan storage lokal terstruktur berdasarkan user ID dengan *safe UUID filename masking*.
* **Validasi MIME-Type & Batas Ukuran**: Mendukung PDF, Images (JPEG/PNG/WebP), Word, dan Excel hingga 10MB.
* **Secure Streaming Download & Deletion**: Pengunduhan aman via stream terdekripsi serta pembersihan berkas fisik otomatis saat data dihapus.

### 6. 🩺 Health Tracker & Life Metrics (`/api/health`)
* **Engine Perhitungan BMI Otomatis**: Kalkulasi indeks massa tubuh, rekomendasi batas berat badan ideal (min-max), dan klasifikasi klinis (*Underweight, Normal, Overweight, Obese*).
* **Riwayat Timbangan & Log Kesehatan**: Pencatatan berat badan periodik, tensi darah, detak jantung, serta deteksi tren perubahan berat.
* **Birthday & Age Engine**: Kalkulasi usia presisi, deteksi ulang tahun hari ini, dan *countdown* hari menuju ulang tahun berikutnya.
* **Health Obligations & Habits**: Manajemen rutinitas kesehatan (harian, mingguan, bulanan) dengan fitur *toggle checklist*.

### 7. 🛡️ Admin Portal & Maintenance (`/api/admin`)
* **Manajemen Pengguna Terpusat**: Melihat seluruh akun pengguna terdaftar beserta ringkasan jumlah aset, transaksi, dokumen vault, dan log kesehatan.
* **Perubahan Role & Reset Password**: Kemampuan mengubah hak akses (*user* / *admin*) dan mereset password akun pengguna.
* **Penghapusan Akun Aman**: Penghapusan akun pengguna (dilengkapi proteksi *anti-self-deletion* untuk admin aktif).
* **Backup & Ekspor Database**: Ekspor seluruh salinan data platform Ladger (pengguna, kategori aset, riwayat snapshot, instrumen, transaksi, metadata dokumen, profil & log kesehatan) dalam format terstruktur JSON (`.json`) dengan sekali klik.
* **Monitoring Kesehatan Sistem**: Pantauan *real-time* penggunaan memori RAM (Heap, Free, Total), versi Node.js runtime, OS platform, dan waktu aktif server (*uptime*).

---

## 🛠️ Tech Stack & Library

* **Runtime & Framework**: Node.js, Express.js (v5)
* **Language**: TypeScript (ESModules)
* **Database & ORM**: PostgreSQL / MySQL via Prisma ORM (v6)
* **Caching & Session**: Redis (`ioredis`)
* **Security & Auth**: JWT (`jsonwebtoken`), `bcrypt`, `helmet`, `cors`, `cookie-parser`
* **Validation**: `zod`
* **File Upload & Encryption**: `multer`, Node.js Built-in `crypto` (AES-256-GCM)
* **Scheduler**: `node-cron`
* **Market Data Provider**: `yahoo-finance2`
* **Logging**: `morgan`

---

## 📋 Ringkasan API Endpoints

| Modul | Method | Endpoint | Deskripsi |
| :--- | :--- | :--- | :--- |
| **Auth** | `POST` | `/api/auth/register` | Pendaftaran pengguna baru |
| | `POST` | `/api/auth/login` | Login & set HTTP-Only JWT cookie |
| | `POST` | `/api/auth/logout` | Logout & clear cookie |
| | `GET` | `/api/auth/me` | Ambil data profil user yang login |
| **Wealth** | `GET` | `/api/wealth/categories` | Ambil semua kategori aset & liabilitas |
| | `POST` | `/api/wealth/categories` | Tambah kategori aset/liabilitas baru |
| | `PUT` | `/api/wealth/categories/:id` | Update rincian kategori |
| | `PATCH` | `/api/wealth/categories/:id/amount` | Update nominal saldo secara instan |
| | `DELETE` | `/api/wealth/categories/:id` | Hapus kategori |
| | `GET` | `/api/wealth/snapshots` | Ambil riwayat snapshot kekayaan bulanan |
| | `POST` | `/api/wealth/snapshots` | Buat snapshot kekayaan manual |
| **Investment** | `GET` | `/api/investment/instruments` | Ambil daftar instrumen portofolio |
| | `POST` | `/api/investment/instruments` | Daftarkan instrumen investasi baru |
| | `GET` | `/api/investment/transactions` | Ambil riwayat transaksi instrumen |
| | `POST` | `/api/investment/transactions` | Tambah transaksi beli/jual |
| | `DELETE` | `/api/investment/transactions/:id` | Hapus transaksi |
| **Currency** | `GET` | `/api/currency/crypto` | Ambil harga live crypto |
| | `GET` | `/api/currency/stocks/quote` | Ambil quote harga saham real-time |
| | `GET` | `/api/currency/stocks/search` | Cari simbol saham / aset pasar |
| **Documents** | `GET` | `/api/documents` | Ambil daftar dokumen vault |
| | `POST` | `/api/documents` | Unggah & enkripsi file dokumen baru (Multipart) |
| | `GET` | `/api/documents/:id/download` | Dekripsi & unduh file dokumen vault |
| | `DELETE` | `/api/documents/:id` | Hapus dokumen dari database & storage fisik |
| **Health** | `GET` | `/api/health/profile` | Ambil profil kesehatan & kalkulasi BMI |
| | `PUT` | `/api/health/profile` | Update profil fisik, target & riwayat |
| | `GET` | `/api/health/logs` | Ambil riwayat log timbangan |
| | `POST` | `/api/health/logs` | Catat log timbangan & kondisi fisik baru |
| | `DELETE` | `/api/health/logs/:id` | Hapus log kesehatan |
| | `GET` | `/api/health/obligations` | Ambil daftar kewajiban & rutinitas sehat |
| | `POST` | `/api/health/obligations` | Buat kewajiban kesehatan baru |
| | `PUT` | `/api/health/obligations/:id` | Update data kewajiban kesehatan |
| | `PATCH`| `/api/health/obligations/:id/toggle` | Toggle status selesai / belum |
| | `DELETE`| `/api/health/obligations/:id` | Hapus kewajiban kesehatan |
| **Admin** | `GET` | `/api/admin/stats` | Ambil statistik sistem & ringkasan metrik platform |
| | `GET` | `/api/admin/users` | Ambil daftar seluruh user & jumlah data tersimpan |
| | `PUT` | `/api/admin/users/:id` | Update nama, role (user/admin), atau reset password |
| | `DELETE`| `/api/admin/users/:id` | Hapus akun pengguna secara permanen |
| | `GET` | `/api/admin/backup` | Ekspor & unduh seluruh salinan database (.json) |

---

## ⚙️ Konfigurasi Environment (`.env`)

Buat file `.env` di folder `backend-ledger/` dengan variabel berikut:

```env
PORT=5000
NODE_ENV=development
CLIENT_URL=http://localhost:5173

# Database Connection (Prisma)
DATABASE_URL="postgresql://user:password@localhost:5432/ledger_db?schema=public"

# Redis Cache Connection
REDIS_HOST=127.0.0.1
REDIS_PORT=6379
REDIS_PASSWORD=

# JWT Secrets
JWT_SECRET=super_secret_jwt_key_ledger_2026
JWT_EXPIRES_IN=7d

# Vault Document Encryption (AES-256-GCM)
STORAGE_ENCRYPTION_KEY=super_secret_aes256_storage_master_key_2026
```

---

## 💻 Panduan Menjalankan

### 1. Instalasi Dependensi
```bash
cd backend-ledger
npm install
```

### 2. Setup Database & Drizzle ORM
```bash
# Push Skema ke Database
npm run db:push

# (Opsional) Generate Migration
npm run db:generate

# (Opsional) Seed Data Admin Awal
npm run db:seed
```

### 3. Menjalankan Server
```bash
# Development Mode (Hot Reload)
npm run dev

# Build TypeScript
npm run build

# Production Mode
npm start
```

---

## 📦 Panduan Lengkap Backup & Restore Database

Panduan ini berguna jika server/komputer Anda mengalami kerusakan atau Anda ingin memindahkan platform Ladger ke server/VPS baru (termasuk Termux 32-bit/64-bit).

---

### A. Cara Mengambil Backup Data (Dari Web):
1. Buka aplikasi Ladger dan **Login menggunakan akun Admin**.
2. Masuk ke halaman **Admin Portal** (`/admin`).
3. Pada panel *Backup & Ekspor Database* (atau tombol di header atas), klik **"Unduh Backup Data (.json)"**.
4. Browser akan otomatis mengunduh file JSON terstruktur dengan nama:
   ```text
   ladger-backup-YYYY-MM-DD.json   (Contoh: ladger-backup-2026-08-10.json)
   ```
5. Simpan file `.json` ini di tempat yang aman (Google Drive, Flashdisk, dsb).

---

### B. Cara Memulihkan (Restore) Data ke Server Baru:

Jika Anda menginstal Ladger di server baru yang datanya masih kosong:

#### 1. Masuk ke folder backend di server baru:
```bash
cd backend-ledger
npm install
```

#### 2. Buat tabel database baru:
```bash
npm run db:push
```

#### 3. Letakkan File Backup JSON:
Salin/pindahkan file `ladger-backup-YYYY-MM-DD.json` yang Anda miliki ke dalam folder **`backend-ledger/`**:
```text
ladger-v0-dev/
├── backend-ledger/
│   ├── ladger-backup-2026-08-10.json  <-- TARUH FILE DI SINI
│   ├── package.json
│   ├── src/
│   └── ...
```

#### 4. Jalankan Perintah Restore:
Di terminal folder `backend-ledger`, jalankan perintah:
```bash
npm run db:restore
```
*(Sistem akan otomatis mendeteksi file backup terbaru di folder tersebut).*

Atau jika ingin menentukan file tertentu secara eksplisit:
```bash
npm run db:restore -- ./ladger-backup-2026-08-10.json
```

#### 5. Data Selesai Dipulihkan!
Skrip [restore-backup.ts](file:///home/mimthokwes/coding/self-project/ladger-v0-dev/backend-ledger/src/scripts/restore-backup.ts) akan memasukkan kembali seluruh data:
- Akun pengguna & password
- Kategori kekayaan & saldo aset
- Riwayat snapshot & arus kas
- Portofolio instrumen saham/kripto & riwayat transaksi
- Metadata berkas dokumen vault
- Profil kesehatan, catatan timbangan & rutinitas sehat

---

### C. 📂 Bagaimana dengan Berkas Fisik Vault (PDF / Foto Dokumen)?
* File `.json` di atas sudah menyimpan seluruh **catatan & metadata dokumen** secara lengkap.
* Untuk berkas fisik terenkripsi asli, file tersimpan di path OS server: `~/Data/documents/`.
* Jika Anda memiliki cadangan folder fisik tersebut, cukup salin folder `documents` ke direktori `~/Data/documents/` di server baru Anda.
