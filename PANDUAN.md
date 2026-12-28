# Panduan Install & Pakai Rihlah v56 (Lokalhost)

Rihlah v56 adalah app lokal-first yang berjalan sepenuhnya di browser kamu melalui localhost. Tidak perlu build, tidak perlu dependencies, tidak perlu backend. Semua data tetap ada di komputer kamu (IndexedDB).

---

## 1. File yang Ada di Repo

| File / Folder | Fungsi |
|---------------|--------|
| `index.html` | App Rihlah v56 lengkap — HTML, CSS, JS inline (~104 KB) |
| `server.ps1` | Server PowerShell HttpListener di port **8787** |
| `pasang.bat` | Installer one-click — bikin shortcut Startup + nyalakan server |
| `media/` | Folder aset media |
| `README.md` | Dokumentasi singkat (English) |
| `PANDUAN.md` | Panduan ini (Bahasa Indonesia) |

---

## 2. Cara Install & Menjalankan

### Opsi A — Satu klik (Direkomendasikan)

Double-klik **`pasang.bat`**. File ini akan:

1. Membuat shortcut di **Windows Startup** (app nyala otomatis saat komputer nyala)
2. Menyalakan server di background (jendela tersembunyi)
3. Membuka browser ke `http://localhost:8787/`

### Opsi B — Manual via PowerShell

Buka PowerShell di folder `gradualist`, lalu jalankan:

```powershell
powershell -ExecutionPolicy Bypass -File .\server.ps1
```

Kemudian buka browser ke: **`http://localhost:8787/`**

Untuk menghentikan server: tutup jendela PowerShell atau akhiri proses `powershell.exe`.

---

## 3. URL Lokalhost

Setelah server menyala, buka:

```
http://localhost:8787/
```

Jika muncul **"connection refused"**, berarti server belum nyala. Jalankan `pasang.bat` atau `server.ps1` dulu.

---

## 4. Teknologi yang Digunakan

- File HTML tunggal (tidak ada framework, tidak ada bundler)
- Server PowerShell `.NET HttpListener` (statis)
- Penyimpanan data lokal via **IndexedDB** (tidak keluar dari komputer kamu)
- Port: **8787**

---

## 5. Jika Lokalhost Tidak Bisa Diakses (Connection Refused)

Masalah paling sering: server belum berjalan atau port 8787 ada konflik registrasi Windows HTTP.sys.

### Langkah perbaikan:

1. **Pastikan server nyala:** Jalankan `pasang.bat` atau `server.ps1`. Cek apakah ada jendela PowerShell yang masih terbuka.

2. **Bersihkan URL ACL yang bermasalah (jika port konflik):**
   Buka PowerShell sebagai **Administrator**, jalankan:
   ```powershell
   netsh http delete urlacl url=http://localhost:8787/
   netsh http delete urlacl url=http://+:8787/
   ```
   Lalu nyalakan ulang `server.ps1`.

3. **Ganti port (jika 8787 terus bermasalah):**
   Edit `server.ps1`, ubah `8787` jadi port bebas lain (contoh `8080`):
   ```powershell
   $l.Prefixes.Add('http://localhost:8080/')
   ```
   Lalu buka `http://localhost:8080/`.

4. **Cek firewall Windows:** Pastikan PowerShell diizinkan untuk menjalankan HttpListener.

---

## 6. Repo GitHub

- Repo: `https://github.com/Abyn-111011/gradualist`
- Branch: `master`
- Clone:
  ```powershell
  git clone https://github.com/Abyn-111011/gradualist.git
  cd gradualist
  .\pasang.bat
  ```

---

## 7. Tentang Versi

**v56** — dibangun dari `Rihlah-v3.zip`, dirilis ke repo gradualist.

Dokumentasi tentang setup OpenCode (MCP server + skills) ada di file terpisah: `MCP_SKILLS_DOKUMENTASI.md`.
