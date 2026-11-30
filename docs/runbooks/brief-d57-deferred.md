# Tugas: verifikasi + lengkapi test D5-D7 (Phase D)

Baca dulu: C:\Users\Hi\Pitipiwpiw\ORCHESTRATION.md (kepemilikan file), C:\Users\Hi\Pitipiwpiw\docs\specs.md §6.4-6.6.

Target (satu-satunya file yang boleh diubah):
- runtime/crates/zeroclaw-memory/src/self_rag.rs (D5)
- runtime/crates/zeroclaw-providers/src/fusion.rs + routing_strategy.rs (D6)
- runtime/crates/zeroclaw-gateway/src/mcp_server.rs (D7 — compile check saja)

Langkah:
1. cd C:\Users\Hi\Pitipiwpiw\runtime && CARGO_TARGET_DIR=C:\Users\Hi\Pitipiwpiw\runtime\target C:\Users\Hi\.cargo\bin\cargo.exe test -p zeroclaw-memory -p zeroclaw-providers -p zeroclaw-gateway --lib (timeout 600; retry bila network [28] timeout)
2. Baca 4 file + kontrak §6.4-6.6. Daftar GAP (signature pub? test perilaku vs tautologi?)
3. Tambah test kurang HANYA di file itu: self_rag — enabled=false (string kosong), min_score filter, blend, top_k; fusion — 2-3 kasus strategy; routing_strategy — resolve per CheapestFirst/LowestLatency/HighestQuality. Ikuti pola test existing. JANGAN ubah API publik.
4. Test hijau + cargo check -p zeroclaw-gateway.
5. Lapor: baseline, gap, test ditambah (nama + yang diverifikasi), hasil akhir.

Larangan: JANGAN cargo clean/update; JANGAN build paralel; JANGAN komit; JANGAN sentuh app/ atau docs/. Disk 4.4GB — hemat.
