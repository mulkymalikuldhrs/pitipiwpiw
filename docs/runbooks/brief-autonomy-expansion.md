# Brief Riset — Ekspansi Autonomy PITIPIWPIW (pra-ADR 0006)

Tanggal: 2026-12-01. Status: riset berjalan (3 jalur paralel). Dokumen ini kerangka keputusan, BUKAN ADR — menunggu hasil riset sebelum ADR 0006 ditulis.

## 1. Permintaan owner (raw)
"kita butuh banyak implementasi untuk membuat project ini lebih autonomous, self autonomous, self awareness, seperti harness self eval, yang mungkin kita tiru hermes yang write skills nya sendiri, recall memory, tau konteks, sesi compact, dan autonomous lainnya, termasuk delegate sub agent, menambahkan personality dan instruksi ke dirinya sendiri seiring berjalan waktu dan aktivitas"

## 2. Dekomposisi mekanisme target (6)

| # | Mekanisme | Definisi kerja | Non-negotiable yang tetap berlaku |
|---|---|---|---|
| M1 | Self-writing skills | Agent mengodifikasi prosedur berulang jadi skill yang dipakai ulang | Skill self-authored = untrusted content; validasi sebelum dipercaya |
| M2 | Memory recall antar-sesi | Agent mengingat keputusan/fakta sesi lampiran di sesi baru | On-device murni; correctable & legible (ADR 0003 §3.3) |
| M3 | Context/session compaction | Sesi panjang diringkas terstruktur tanpa kehilangan kontrak kerja | Kontrak docs (agents.md) tidak boleh lenyap oleh ringkasan |
| M4 | Sub-agent delegation | Tugas besar dipecah ke agent anak ber-context sendiri | Semua aksi berbahaya tetap lewat Izin Dulu (ADR 0002 §5) |
| M5 | Self-modifying personality/instructions | Agent menambah aturan/personality ke dirinya seiring waktu | Correctable & legible; owner bisa edit/hapus; jejak audit |
| M6 | Harness self-eval | Eval loop internal: agent menilai output sendiri sebelum klaim selesai | G1-G8 gates tetap kontrak; eval tidak menurunkan gate |

## 3. Dasar yang sudah ada di vendored runtime (pin 6c78ba5) — pra-bukti, dikonfirmasi gap analysis
- M1: crate `plugins` (agentskills.io format, WASM + skill-only) + crate `sop-graph` (graf prosedur).
- M2: crate `memory` (hybrid_search, hygiene, budget) — pattern Self-RAG di agent loop.
- M3: crate `memory` budget.rs/hygiene.rs (compaction ada di level memori, belum di level sesi/context window).
- M4: crate `spawn` + `channels` (ACP + banyak channel) + `eval` observer/replay.
- M5: belum ada padanan langsung; kandidat dasar = ADR 0003 §3.2 prompt evolution (teks kontekstual inject ke preamble).
- M6: crate `eval` (case/grader/runner/replay/observer) — eval harness sudah ada; yang belum = eval dipanggil oleh agent itu sendiri (self-gate).

## 4. Pertanyaan riset
- Jalur 1 (internal, GapAutonomy): konfirmasi §3 per crate, isi kolom "yang hilang" per mekanisme.
- Jalur 2 (eksternal, RisetSelfSkill): pola self-writing skills (Voyager, Anthropic Skills, Letta, OpenHands, dst) — trigger, validasi, isolasi, lifecycle.
- Jalur 3 (eksternal, RisetOrchestrate): pola delegation / recall / compaction / self-modify — 4 tabel pola + URL.

## 5. Aturan main ekspansi ini (pra-keputusan, tegas)
1. **Kontrak dulu**: tidak ada kode sebelum ADR 0006 diterima owner — konsisten aturan proyek.
2. **Semua self-authored content (skill, memori, instruksi baru) = untrusted** sampai lewat gate: eval harness atau Izin Dulu untuk yang berbahaya.
3. **Legible & correctable**: semua yang dipelajari agent harus bisa dilihat + diedit + dihapus owner (ADR 0003 §3.3).
4. **On-device murni** untuk M2/M3/M5.
5. **Izin Dulu tetap pintu** — M4/M5 tidak membuat jalur bypass approval.
6. **Nama**: semuanya istilah persona (Gundukan, Kandang, Pintu, dll), tanpa nama eksternal di docs.

## 6. Output yang akan mengikuti riset
1. ADR 0006 — mekanisme yang diadopsi dari sumber mana, kontrak per fase (F1..Fn), apa yang eksplisit TIDAK diambil.
2. Update todo.md fase baru.
3. Lapor ke owner untuk keputusan.
