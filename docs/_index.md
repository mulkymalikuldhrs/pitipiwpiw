# PITIPIWPIW — Indeks Dokumentasi

Tanggal: 2026-12-02  
Status: PITIPIWPIW v0.1.5 (rilis Windows: studio, i18n ID/EN, katalog, MCP stdio)

---

## Mulai Dari Sini

| Kebutuhan | Baca |
|-----------|------|
| Baru gabung / onboarding agent | [soul.md](./soul.md) → [agents.md](./agents.md) |
| Aturan nama & kosakata (WAJIB) | [persona.md](./persona.md) |
| Pahami produk | [prd.md](./prd.md) |
| Pahami arsitektur & aliran data | [architecture.md](./architecture.md) |
| Implement skeleton (Phase D) | [specs.md](./specs.md) |
| Buat UI | [design.md](./design.md) |
| Verifikasi selesai | [criteria.md](./criteria.md) (G1-G8) |
| Navigasi file/struktur | [graph.md](./graph.md), [structure.md](./structure.md) |
| Keputusan arsitektur | [ADR 0001](./adr/0001-pemisahan-jendela-inti.md), [ADR 0002](./adr/0002-pitipiwpiw-identity-integration.md), [ADR 0003](./adr/0003-antarmuka-proaktif-dan-personalisasi.md), [ADR 0004](./adr/0004-ambil-implementasi-duct-dhaheros.md), [ADR 0005](./adr/0005-fallback-satu-window-e2.md), [ADR 0006](./adr/0006-ekspansi-autonomy.md) |
| Deploy | [runbooks/deploy-windows.md](./runbooks/deploy-windows.md) |
| Debug memory | [runbooks/debug-memory.md](./runbooks/debug-memory.md) |
| Konteks rencana asal | [blueprint.md](./blueprint.md) |

---

## Daftar Lengkap (18)

1. [soul.md](./soul.md) — identitas proyek, preferensi engineering, batasan
2. [persona.md](./persona.md) — identitas, tabel pemetaan nama, aturan humor, gaya tulis
3. [prd.md](./prd.md) — kebutuhan produk, FR/NFR, risiko
4. [architecture.md](./architecture.md) — dual workspace, crate map, sequence diagram
5. [specs.md](./specs.md) — kontrak REST, symbol anchors inti, skeleton contracts
6. [design.md](./design.md) — token visual antislop-ui, komponen, aksesibilitas
7. [criteria.md](./criteria.md) — gate G1-G8 + bukti + allow-list warnings
8. [agents.md](./agents.md) — panduan kerja coding agents, constraint kritis
9. [blueprint.md](./blueprint.md) — rencana blueprint sumber (approved)
10. [graph.md](./graph.md) — peta file + dependensi antar dokumen
11. [structure.md](./structure.md) — manifest detail, toolchain, sparse checkout
12. [adr/0001-pemisahan-jendela-inti.md](./adr/0001-pemisahan-jendela-inti.md) — pemisahan jendela dan inti (nested workspace)
13. [adr/0002-pitipiwpiw-identity-integration.md](./adr/0002-pitipiwpiw-identity-integration.md) — identitas penuh + integrasi tiga lapis (Pintu Pipipiw, Kandang, Pipa)
14. [adr/0003-antarmuka-proaktif-dan-personalisasi.md](./adr/0003-antarmuka-proaktif-dan-personalisasi.md) — pill notch, Denyut personalisasi, Wawasan /insight
15. [adr/0004-ambil-implementasi-duct-dhaheros.md](./adr/0004-ambil-implementasi-duct-dhaheros.md) — apa yang diambil dari DUCT & DhaherOS, kontrak per fase E
16. [adr/0005-fallback-satu-window-e2.md](./adr/0005-fallback-satu-window-e2.md) — fallback satu-window popup Izin Dulu, E2b ditunda dengan stop-loss spike
17. [_index.md](./_index.md) — file ini
18. [runbooks/deploy-windows.md](./runbooks/deploy-windows.md) — SOP build & deploy
19. [runbooks/debug-memory.md](./runbooks/debug-memory.md) — SOP diagnosis memory
20. [adr/0006-ekspansi-autonomy.md](./adr/0006-ekspansi-autonomy.md) — ekspansi autonomy: self-skills, recall, kompaksi, delegasi, self-modify (usulan owner)
21. [runbooks/brief-autonomy-expansion.md](./runbooks/brief-autonomy-expansion.md) — brief riset pra-ADR 0006 + dekomposisi mekanisme target

---

## Status Eksekusi

| Phase | Isi | Status |
|-------|-----|--------|
| A | Foundation: workspace, toolchain, sparse runtime, app skeleton, cargo check core | SELESAI (cargo check 3 crates PASS 10m54s) |
| B | Dokumen `docs/` | SELESAI (19 file .md: 13 root docs + 4 ADR + 2 runbook) |
| C | Root manifests (README, AGENTS, CLAUDE, SOUL, CHANGELOG, TODO) | SELESAI |
| D | Skeletons: gateway, overlay (Gundukan), theme, self_rag, fusion, routing_strategy, mcp_server (endpoint internal) | SEBAGIAN (D1-D4 selesai; D5-D7 runtime tertunda) |
| E | Antarmuka proaktif: E1 Gundukan Mini, E2 Izin Dulu popup, E-vis tahap 1 (hidden-until-hover) + tahap 2 (opsi user Clock/StripInvis persist) | SEBAGIAN (E1, E2, E-vis tuntas; E3-E5 + E2b menunggu; verifikasi visual owner pending) |
| G1-G8 | Gates | SEBAGIAN (G1/G2/G7/G7.5 app LULUS — test kini 21/21; G8 + varian --workspace tertunda) |

Catatan verifikasi: cargo check penuh 3 crates terverifikasi; `cargo check --workspace` penuh (G1) dan gates lain BELUM dijalankan — lihat criteria.md sebelum mengklaim.

---

## Aturan Dokumen

- Bahasa Indonesia; update versi + tanggal saat mengubah.
- Nama mengikuti [persona.md](./persona.md) — nama internal vendored hanya sebagai file path di runbook developer.
- Cross-ref relatif; jalankan G5 setelah menambah dokumen.
- Keputusan material baru → ADR baru (0003, 0004, ...).
