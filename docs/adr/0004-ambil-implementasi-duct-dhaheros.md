# ADR 0004 — APA yang Diambil dari DUCT & DhaherOS (dan Bagaimana)

Tanggal: 2026-11-30
Status: Diterima
Konteks: Prasyarat Fase E — kontrak implementasi harus jelas SEBELUM kode, per permintaan owner.
Sumber: `gitlab.com/mulkymalikuldhr/duct` (v0.5.0, Node) + `mulkymalikuldhr/dhaheros` (1.0.0, Rust) — keduanya MIT, milik yang sama.
Memperpanjang: ADR 0002 (integrasi tiga layanan), ADR 0003 (Gundukan/Denyut/Wawasan).

---

## 1. Prinsip Pengambilan

1. **Kontrak, bukan kode.** DUCT = Node.js, DhaherOS = Rust dengan crate policy yang bisa langsung dipakai. UI PITIPIWPIW (app/) tidak mengambil kode keduanya sama sekali — hanya menuruti kontrak REST-nya. Yang boleh "diambil" dari crate `dhaheros/policy` adalah tipe Rust yang di-port (copy-paste kecil, MIT + attribution), bukan depend crate.
2. **DhaherOS adalah pemilik keputusan (Aturan Main), DUCT adalah pipa.** UI berbicara REST ke keduanya sesuai ADR 0002; UI tidak pernah mengevaluasi policy sendiri — UI hanya *menampilkan* keputusan dan mengirim keputusan user.
3. **Izin Dulu = antrian approval DhaherOS yang dirender di Gundukan.** Titik. Tidak ada mesin approval kedua di UI.

---

## 2. Ambil dari DUCT (`duct`, Node, :3000)

### 2.1 Header aktor `x-duct-actor` (SUDAH di-adopt, ADR 0002 §3.1)
- Kontrak: setiap request dari UI WAJIB bawa `x-duct-actor: human:owner`. Tanpa header → tercatat `human:local` di audit.
- Implementasi di UI: konstanta di `gateway.rs`, dites di G2 (kasus header ada/tidak ada).

### 2.2 Protokol A2A + MCP relay (dipakai apa adanya, via Pipa)
- UI tidak perlu tahu detail A2A/MCP — semua lewat `/a2a` dan `/mcp/relay` milik Pipa. UI hanya menerima ringkasannya via Kandang.

### 2.3 Siklus Run ala Orbit (`src/orbit.js`) — AMBIL KONSEP STATUS
- Empat langkah `open → context → event → result → close` menjadi dasar state machine pill FR-12: `idle / working / waiting / done / error` (ADR 0003 §4).
- Ambil aturan eskalasinya: hasil dengan trust `exploratory` TIDAK dihitung selesai → masuk `needs_you`. UI menerjemahkan `needs_you` menjadi tampilan Izin Dulu di pill. Error/conflict otomatis eskalasi ke `needs_you/fix|decide` — pill menampilkan warna error, bukan diam.
- Ambil aturan "silent run": run yang `lastSeenAt` lebih tua dari ambang → `incomplete` → pill menampilkan "nunggu, mungkin mati" (jangan tampil sehat).

### 2.4 Keputusan & Pengetahuan (`duct decide`) — AMBIL KONSEP, tunggu E3
- `decision` (arah untuk run berikutnya) vs `knowledge` (fakta ratifikasi). Pengisian `decision` oleh agent butuh approval human; oleh owner bebas.
- PITIPIWPIW memetakan ini ke Denyut (E3): sinyal `Stop-nanya` user = `decision` yang di-file owner; tidak butuh approval, tapi tercatat di audit.

### 2.5 Audit dengan redaksi (pola, bukan kode)
- Setiap keputusan (Boleh/Jangan dari pill) tercatat append-only dengan secrets redacted. UI tidak menulis audit sendiri — ia memicu endpoint Kandang yang menulis. Kontrak UI: kirim `{actor, target, action, scope, params_hash, decision, reason}`.

---

## 3. Ambil dari DhaherOS (`dhaheros`, Rust, :7420)

### 3.1 Policy engine — copy kecil + attribution (satu-satunya pengambilan kode)
- `crates/policy/src/lib.rs` (~350 baris, MIT): `PolicyEngine::evaluate` (first-match-wins, absent filter = any), `match_pattern` (glob `*`/`?`, dua-pointer tanpa regex), `params_hash` (SHA-256 atas canonical JSON sorted-key), `ApprovalBinding::matches`, `ApprovalStatus` (`Pending/Approved/Denied/Used/Expired`).
- Keputusan: port ke `app/src/policy_view.rs` (hanya tipe yang UI butuh untuk *menampilkan* binding & hash, BUKAN evaluasi) dengan header `// Ported from DhaherOS crates/policy (MIT) © 2026 Mulky Malikul Dhaher`. UI tetap tidak pernah memutuskan allow/deny — hanya menampilkan `Decision {decision, rule_id, reason}` dari server.
- Alternatif yang ditolak: depend crate `dhaheros-policy` langsung — menabrak dinding ADR 0001 (UI tanpa depend crate internal/eksternal dari proyek sebelah), dan menyeret axum/serde versi berbeda.

### 3.2 Kontrak approvals (sumber kebenaran untuk E2 Izin Dulu)
- `GET /api/approvals?status=pending` → baris berisi `id, actor, target, action, scope, params_hash, status, mission_id, created_at, expires_at, decided_at, decided_by`.
- `POST /api/approvals/{id}/approve` → tampilan pill tombol **Boleh**. `409` kalau bukan pending (UI tampilkan "sudah diputuskan/tempo habis", bukan error mentah).
- `POST /api/approvals/{id}/deny` dengan body `{"reason": "…"}` → tombol **Jangan**. UI selalu kirim reason singkat dari pilihan user (mis. "nanti", "jangan", teks bebas).
- Semantik binding yang HARUS ditampilkan pill dengan jujur: approval terikat `actor + target + action + scope + params_hash` — satu pakai, tempo habis (`approvals_ttl_sec`), ganti satu parameter = batal. Pill menampilkan hash pendek (8 char pertama) + target + action, bukan "izinkan semuanya".

### 3.3 Auth & origin (SUDAH di-adopt, ADR 0002 §3.2-3.3, sekarang dengan presisi dari API.md)
- Bearer `KANDANG_HUB_TOKEN` (mirror `DHAHEROS_HUB_TOKEN`) untuk semua `/api/*` KECUALI `/api/health`. Header alternatif `x-dhaheros-token` ada, tapi UI pakai `Authorization: Bearer` saja.
- Origin check server-side: foreign Origin ditolak; Host harus loopback. UI tidak perlu apa-apa, tapi G2 menguji bahwa klien menolak bicara ke origin non-loopback (fail-closed di sisi klien juga).

### 3.4 Mission state machine (konsep untuk FR-12 & smart alarm E4)
- `QUEUED → RUNNING → SUCCEEDED | FAILED | RETRYING | CANCELLED`; lease + compare-and-set; boot recovery → RETRYING; kill switch berhenti klaim baru tapi API/audit tetap hidup.
- UI memetakan: `RETRYING` → pill warna kuning "nyoba lagi", kill switch on → pill "istirahat dipaksa", bukan diam.
- Jangan duplikasi scheduler di UI. UI hanya membaca `GET /api/status` (stats + pending_approvals + policy summary) — satu endpoint polling 5 detik untuk semua FR-12.

### 3.5 `GET /api/policy/check` (dry-run) — konsep tampilan "kenapa ditolak"
- Sebelum mengirim aksi, UI TIDAK memanggil ini (gateway internal yang memanggil). UI hanya menampilkan `reason` dari decision terakhir. Kalau suatu saat user bertanya "kenapa ditolak", jawabannya ada di audit — Wawasan (E5) membaca audit, bukan mengubah policy.

---

## 4. Peta E → Sumber

| Fase | Ambil dari | Kontrak konkret |
|---|---|---|
| E1 Gundukan Mini | ADR 0003 + not-duct | window FFI lokal (sudah ada) |
| E2 Izin Dulu | DhaherOS §3.2 + DUCT orbit §2.3 | endpoints approvals + `x-duct-actor` + Bearer |
| E3 Denyut v0 | DUCT decide §2.4 | sinyal user → decision owner, tercatat |
| E4 Smart alarm | DhaherOS mission state §3.4 | polling `/api/status` 5 detik, mapping RETRYING/kill-switch |
| E5 Wawasan | DUCT audit §2.5 | baca audit via Kandang (read-only), render reason |
| FR-12 status live | DUCT orbit + DhaherOS stats | state machine pill dari `/api/status` |

## 5. Yang EKSPLISIT TIDAK diambil

- **Web console DhaherOS/DUCT** — UI-nya adalah Gundukan, bukan browser. Tidak ada webview kedua.
- **Scheduler/colony routing (8 peran)** — milik DhaherOS; UI tidak menggandakan.
- **MQTT adapter, Desktop Commander sandbox, vault/inbox DUCT** — bukan permukaan UI.
- **Regenerasi policy dari UI** — Aturan Main diedit via file/dhaheros CLI oleh operator, bukan dari pill.

## 6. Konsekuensi & Test (masuk G2)

| Kasus test | Dari |
|---|---|
| Request tanpa `x-duct-actor` → tercatat `human:local` | DUCT §2.1 |
| Bearer salah/absen pada `/api/*` (bukan health) → 401 | DhaherOS §3.3 |
| Origin non-loopback → ditolak (server) + klien menolak mengirim (klien) | DhaherOS §3.3 |
| `approve` pada approval non-pending → 409 ditangani mulus di pill | DhaherOS §3.2 |
| Params berubah setelah approval → approval invalid (hash mismatch) | DhaherOS §3.1 |
| Trust `exploratory` → pill tampil `needs_you`, bukan done | DUCT §2.3 |
| Kill switch on → pill "istirahat dipaksa" | DhaherOS §3.4 |

## Referensi

- [ADR 0002](./0002-pitipiwpiw-identity-integration.md) — tiga layanan, header aktor, Bearer, loopback
- [ADR 0003](./0003-antarmuka-proaktif-dan-personalisasi.md) — pill, personalisasi, insight
- DUCT README + `docs/AGENT-PROTOCOL.md` + `src/policy.js` (pin `main` 2026-11-26)
- DhaherOS README + `docs/API.md` + `crates/policy/src/lib.rs` (pin `main` 2026-11-26)
