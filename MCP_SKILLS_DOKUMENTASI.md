# Dokumentasi MCP Server & Skills (OpenCode)

File ini mencakup semua setup OpenCode yang terpasang di mesin ini dan berlaku untuk setiap project, termasuk repo `gradualist`.

---

## 1. MCP Server: document-generator

### Konfigurasi

File: `C:\Users\abyan\.config\opencode\opencode.json`

```json
{
  "$schema": "https://opencode.ai/config.json",
  "mcp": {
    "servers": {
      "document-generator": {
        "type": "local",
        "command": ["npx", "-y", "document-generator-mcp@latest"],
        "protocol": "legacy"
      }
    }
  }
}
```

### Sumber

Dari `thiagotw10/document-generator-mcp` — menghasilkan dokumen Word (`.docx`) dan PDF dari Markdown, dengan template, highlight kode, dan paginasi pintar.

### Alat (Tools)

| Alat | Fungsi |
|------|--------|
| `gerar_documento_word` | Buat dokumen Word. Gunakan `formato: "ambos"` untuk Word + PDF sekaligus |
| `gerar_documento_pdf` | Buat dokumen PDF saja |

### Catatan Penting (Windows)

- Argumen `--cache /tmp/...` dari dokumentasi server **diabaikan** karena itu path Unix. Tidak digunakan di Windows.
- Output dokumen tersimpan di `./generated_documents/` relative ke folder project tempat server dijalankan.
- Jika alat MCP belum muncul di katalog sesi OpenCode, jalankan `/reload` (atau `/mcps`) untuk memuat ulang config. Perubahan config dimuat langsung tanpa restart.
- Fallback jika alat tidak muncul: panggil server langsung melalui stdio (`initialize` → `notifications/initialized` → `tools/call`). Di Windows, spawn via `cmd.exe /c npx.cmd ...` — `spawn('npx.cmd')` langsung akan gagal dengan EINVAL pada Node 26/Windows.

### Dokumen yang sudah dihasilkan

Di folder `gradualist/generated_documents/`:

- `gradualist-documentation_1798448872942.docx` (12.9 KB)
- `gradualist-documentation_1798448873056.pdf` (12.9 KB)

Keduanya berisi dokumentasi 12 bagian tentang project gradualist (overview, fitur per tampilan, arsitektur, model data, timer, chart, desain, URL state, cara menjalankan, struktur project, troubleshooting, perbaikan masa depan).

---

## 2. Skills yang Terpasang

Lokasi: `C:\Users\abyan\.config\opencode\.agents\skills\` (scope global)
Dipinjam dalam: `skills-lock.json`

### a) web-design-guidelines

- Sumber: `vercel-labs/agent-skills`
- Digunakan untuk audit dan upgrade UI/aksesibilitas app gradualist
- Perbaikan yang diterapkan:
  - Bug header kalender / `dow`
  - Crash `classList.add('btn.primary')` di tasks
  - Bug `[object Object]` dan tersembunyi textarea di journal
  - Tema yang tidak tersimpan
  - Styling select/input di dark mode
  - Tombol close modal
  - Penyeberakan huruf hari (day-letter alignment)
  - Distorsi SVG `preserveAspectRatio`
  - Tambah skip link, focus state, `aria-*`, `Intl.*`, reduced-motion
  - URL-synced view/filter/week (contoh: `#tasks?filter=active`)

### b) setup-matt-pocock-skills

- Sumber: `mattpocock/skills`
- Scaffolding dokumentasi repo interaktif / issue tracker (`disable-model-invocation: true`)
- Tidak mengubah kode UI
- Muat secara eksplisit hanya jika diminta

### Pengelolaan

Kelola skill via perintah `npx skills list` / `npx skills add ...`. Jangan mengedit folder skill yang terpasang secara manual.

---

## 3. AGENTS.md

File: `C:\Users\abyan\.config\opencode\AGENTS.md`

Instruksi ringkas untuk sesi OpenCode masa depan agar tidak melakukan kesalahan dan ramp-up cepat. Termasuk:

- Batas antara config global (bukan git repo) dan project `gradualist/` (git repo, branch `master`, belum ada commit)
- `service.json` berisi password rahasia — jangan cetak, salin, commit, atau bagikan
- Quirk shell agent Windows (PATH stale, perlu refresh sebelum `node`/`npm`/`npx`)
- Konfigurasi MCP `document-generator` + fallback stdio + fix spawn Windows
- Konvensi skill (kelola via `npx skills`, jangan edit manual)
- Deliverable `gradualist/index.html` tunggal (tidak ada build/dependency)
- File Rust/Axum lama (`Cargo.toml`, `src/main.rs`, `static/index.html`) tidak digunakan
- Penyimpanan data via `localStorage` key `gradualist_data`, seed hanya jika kosong
- Desain: cozy minimalist, aksen earthy, **tanpa emoji**, tanpa AI
- Tidak ada test suite/linter/build — verifikasi JS via `node --check` pada blok `<script>` yang diekstrak, lalu cek `http://localhost:8001` mengembalikan 200

---

## 4. Struktur Folder Project

```
gradualist/
├── index.html          # App Rihlah v56 (single-file, port 8787 via server.ps1)
├── server.ps1          # PowerShell HttpListener server (port 8787)
├── pasang.bat          # Installer one-click (Startup shortcut + launch)
├── RUN.CMD             # Launcher lama gradualist (port 8001 via serve.ps1)
├── serve.ps1           # Server lama gradualist (port 8001)
├── README.md           # Dokumentasi singkat (English)
├── PANDUAN.md          # Panduan install & pakai (Bahasa Indonesia)
├── MCP_SKILLS_DOKUMENTASI.md  # Dokumentasi MCP & skills (file ini)
├── media/              # Aset media
├── Cargo.toml          # (Lama, tidak digunakan — Rust/Axum)
├── src/main.rs         # (Lama, tidak digunakan — Rust/Axum)
├── static/index.html   # (Lama, versi UI yang lebih kecil)
├── generated_documents/
│   ├── gradualist-documentation_1798448872942.docx
│   └── gradualist-documentation_1798448873056.pdf
```

---

## 5. Catatan untuk Sesi OpenCode Masa Depan

- `opencode.json` dan `AGENTS.md` berada di folder global `~/.config/opencode`, berlaku untuk semua project di mesin ini.
- Skill di `.agents/skills/` juga global, tersedia di setiap project.
- MCP `document-generator` perlu `/reload` sekali di sesi baru agar alat muncul di katalog.
- Data app disimpan di `localStorage` browser untuk `localhost:8787`. Membersihkan site data akan reset ke data demo.
- Repo GitHub: `https://github.com/Abyn-111011/gradualist` (branch `master`, publik).
