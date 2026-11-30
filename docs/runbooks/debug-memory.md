# PITIPIWPIW — RUNBOOK: Debug Memory (Pipipiw Core)

Tanggal: 2026-11-28  
Versi: 1.1  
Audience: Developer/agent yang mendiagnosis masalah memori di inti (Pipipiw Core)

Catatan: crate di bawah adalah kode internal vendored di `runtime/` — namanya hanya muncul sebagai file path di runbook ini dan TIDAK diubah.

---

## 1. Peta Modul Memory

```
runtime/crates/
├── zeroclaw-api/src/memory_traits.rs   # Memory trait (baris 186-787, 50+ method)
├── zeroclaw-memory/
│   ├── src/vector.rs                   # hybrid_merge, vector search
│   ├── src/rerank.rs                   # blended_score (final scoring)
│   └── src/self_rag.rs                 # [D5] injected_memory_preamble
└── zeroclaw-agent/src/loop_.rs         # ToolLoop.injected_memory_preamble (baris ~25)
```

---

## 2. Gejala → Diagnosis Cepat

| Gejala | Kemungkinan sebab | Cek pertama |
|--------|-------------------|-------------|
| Hasil search tidak relevan | blend/weight salah; embedding model beda dim | `GET /memory/stats` → `vector_dim` konsisten? |
| Memory tumbuh terus | Compaction tidak jalan | `GET /memory/stats` → `total_entries` vs index size |
| `/memory/search` 408 | Vector index besar + query scan penuh | top_k, index size MB |
| Self-RAG preamble kosong | min_score terlalu tinggi / memory kosong | Trace `self_rag.rs` output + stats |
| Cek Napas degraded (memory: not ok) | Index korup / OOM | Log inti, restart service |

---

## 3. Prosedur Debug Step-by-Step

### 3.1 Kumpulkan state

```bash
curl http://127.0.0.1:42617/api/v1/memory/stats
curl http://127.0.0.1:42617/api/v1/memory/search -X POST \
  -H "Content-Type: application/json" \
  -d '{"query":"<query bermasalah>","top_k":10,"blend":0.5}'
```

Catat: `total_entries`, `vector_dim`, `hybrid_config`, dan skor hasil teratas.

### 3.2 Verifikasi hybrid scoring

1. Jalankan query sama dengan `blend=0.0` (vector murni) → catat skor.
2. Jalankan dengan `blend=1.0` (keyword murni) → catat skor.
3. Bandingkan dengan `blend=0.5`. Skor hybrid harus di antara keduanya (bila monotonic) — jika tidak, inspeksi `blended_score` di `rerank.rs`.

### 3.3 Cek self-RAG injection

```bash
# Preamble terlihat di log inti (tracing) saat agent loop jalan
grep -n "injected_memory_preamble" runtime/crates/zeroclaw-agent/src/loop_.rs
```

Jika preamble kosong:
- `SelfRagConfig.min_score` terlalu tinggi → turunkan sementara ke 0.0
- `top_k` = 0 → perbaiki config
- Memory kosong → POST beberapa entry dulu

### 3.4 Unit test targeted

```powershell
cd C:\Users\Hi\Pitipiwpiw\runtime
$env:CARGO_TARGET_DIR = "C:\Users\Hi\Pitipiwpiw\app\dx-target"
cargo test -p zeroclaw-memory self_rag
cargo test -p zeroclaw-memory
```

### 3.5 Isolasi via app (jika perlu)

PITIPIWPIW App MemoryTab (FR-4): query + lihat hasil terurut — untuk membandingkan hasil via UI vs curl (menyingkirkan app dari equation bila hasil beda).

---

## 4. Fix Umum

| Masalah | Fix | Lokasi |
|---------|-----|--------|
| Dim mismatch setelah ganti model embedding | Reset index + re-ingest semua entry | config inti + memory service |
| Skor hybrid aneh | Cek bobot di `hybrid_config` (sum = 1.0) | `zeroclaw.toml` |
| Compaction tidak jalan | Trigger manual: `POST /memory/compact` | lalu jadwalkan periodik |
| min_score terlalu agresif | Turunkan di `SelfRagConfig` | `self_rag.rs` / config |

---

## 5. Escalation

Bila langkah 3.1-3.4 tidak menemukan sebab:
1. Kumpulkan: log inti (tracing), output `/memory/stats`, query + hasil curl, versi (0.9.0).
2. Cek upstream issues untuk gejala serupa (jangan patch kode vendored di repo ini — pin v0.9.0).
3. Workaround sementara boleh di `app/` (mis. re-ranking di client) — catat di CHANGELOG sebagai workaround, bukan fix.

---

## 6. Larangan

- Patch file upstream `runtime/` crates untuk "fix" bug memory (pin tag — buat ADR dulu bila terpaksa)
- Hapus index tanpa backup
- Naikkan `top_k` besar-besaran untuk "memperbaiki" hasil (memperburuk latensi)

---

*Referensi: [specs.md](../specs.md) §2.1 (Memory anchors), [deploy-windows.md](./deploy-windows.md) untuk build.*
