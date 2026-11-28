# ADR 0001 — pemisahan jendela dan inti

Tanggal: 2026-11-27  
Status: Diterima  
Konteks: Blueprint PITIPIWPIW (disetujui user)

---

## Konteks

PITIPIWPIW terdiri dari dua domain yang berbeda siklusnya:

1. **Inti (Pipipiw Core)** — runtime vendored, pin v0.9.0 tag `6c78ba5` (29 workspace members, `[workspace.dependencies]` kompleks). Nama internalnya vendored; di docs kita sebut "Pipipiw Core" atau "si inti" ([persona.md](../persona.md)).
2. **Jendela** — UI desktop Dioxus 0.7.5 yang kita tulis sendiri, konsumsi inti via REST (HTTP), bukan via dependency crates langsung.

Pilihan yang dipertimbangkan:

| Opsi | Deskripsi | Masalah |
|------|-----------|---------|
| A. Satu workspace besar | Root Cargo.toml memuat app + semua runtime crates | Harus mereplikasi `[workspace.dependencies]` inti (29 crates) — rapuh, drift saat upstream update; patch conflict |
| B. Fork penuh + vendor | Fork upstream, app jadi member | Merge burden per upstream release; build lama; disk besar (C: kritis) |
| C. Nested independent workspaces | Root members=["app"], exclude=["runtime"]; runtime punya Cargo.toml sendiri | Perlu dua langkah build (root untuk app, runtime untuk crates) |
| D. App sebagai dependency crates runtime | `pitipiwpiw-app` depends_on crate inti | Versi drift, compile time besar, coupling tak perlu (komunikasi via REST saja) |

## Keputusan

**Opsi C — Nested independent workspaces.**

```toml
# PITIPIWPIW/Cargo.toml (root)
[workspace]
resolver = "2"
members = ["app"]
exclude = ["runtime"]
```

- `runtime/` = sparse checkout v0.9.0 tag `6c78ba5`, workspace upstream utuh (tidak diubah; nama internal vendored, tidak disebut di docs).
- `app/` = crate kita, zero dependency ke crate inti; integrasi murni via Pintu Pipipiw REST (lihat [specs.md](../specs.md)).
- Sparse checkout mode `--no-cone` exclude-heavy (`!/demo !/www !/site !/docs/book !/research !/spikes !/perf`) — cone include-list terbukti whack-a-mole terhadap member list panjang (xtask, tools, tests/fixtures).

## Konsekuensi

**Positif**:
- Upstream update = replace `runtime/` + re-check; app tidak tersentuh.
- Build app cepat (tidak menarik 29 crates).
- Disk lebih kecil (sparse; C: kritis 1.5 GB).
- Tidak ada patch fork — pin tag murni.

**Negatif**:
- Dua perintah build (`cargo check` di root utk app, di `runtime/` utk crates).
- Types REST di-mirror manual di `app/src/gateway.rs` (drift risk → mitigasi: integration test terhadap inti hidup, G2).
- rust-analyzer perlu dua root (terdokumentasi di [structure.md](../structure.md)).

## Alternatif yang Ditolak (dengan alasan)

- **Opsi A**: replikasi `[workspace.dependencies]` 29 crates terbukti rapuh di uji coba pertama (member whack-a-mole).
- **Opsi B**: disk + maintenance melebihi nilai untuk Phase 1.
- **Opsi D**: coupling compile-time tidak dibutuhkan — kontrak REST di specs.md cukup; justru mirror types minimal lebih stabil.

## Referensi

- [architecture.md](../architecture.md) — dual workspace diagram
- [structure.md](../structure.md) — sparse checkout detail + bukti
- [criteria.md](../criteria.md) — G1 evidence (cargo check pass)
- [ADR 0002](./0002-pitipiwpiw-identity-integration.md) — dinding identitas + integrasi tiga lapis
- Blueprint plan: `blueprint.md` section 8 (non-goals: fork push)
