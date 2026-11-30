# ADR 0006 — Ekspansi Autonomy: Self-Skills, Recall, Kompaksi, Delegasi, Self-Modify

Tanggal: 2026-12-01
Status: Usulan (menunggu keputusan owner)
Memperpanjang: [ADR 0003](./0003-antarmuka-proaktif-dan-personalisasi.md) (personalisasi on-device), [ADR 0004](./0004-ambil-implementasi-duct-dhaheros.md) (pola pengambilan)
Riset sumber: 3 jalur paralel 2026-12-01 — (a) gap analysis vendored runtime pin `6c78ba5` (crate-by-crate, bukti path), (b) pola self-writing skills eksternal (Voyager arXiv 2305.16291, Anthropic Agent Skills/skill-creator, agentskills.io spec, claude-learns, Letta MemFS/dreaming, OpenHands microagents→Skills, ACE arXiv 2510.04618, AWM arXiv 2409.07429, OWASP AST05), (c) pola delegation/recall/compaction/self-modify (OpenAI Agents handoff, Claude agent-teams worktree/mailbox, Letta memory blocks + archival + hierarki, Claude memory tool + compaction threshold/strategic, OpenHands Condenser, JetBrains masking arXiv 2508.21433, CoALA arXiv 2309.02427, Letta persona self-edit, strands-coder, self.md risk matrix, compositional drift arXiv 2604.14717, decision ledger, Meta Rule of Two). Detail tabel di `docs/runbooks/brief-autonomy-expansion.md` + transkrip riset.

---

## 1. Konteks

Owner minta project lebih autonomous: harness self-eval, agent menulis skill-nya sendiri (ala Hermes), recall memory, sadar konteks & kompaksi sesi, delegate sub-agent, dan menambah personality/instruksi ke dirinya sendiri seiring waktu.

Temuan kunci gap analysis (bukti path di runtime vendored):

| Mekanisme | Sudah ada (primitif) | Yang hilang |
|---|---|---|
| M1 Self-writing skills | SkillCreator (refleksi eksekusi sukses → SKILL.md, dedup embedding) di `runtime/src/skills/creator.rs`; SkillImprover cooldown + atomic write (`improver.rs`); tool `skill_manage`; config `[skills.skill_creation]` | Eval-gated promotion (eval runner live mode "not implemented", replay only); approval gate skill auto-created; statistik pemakaian |
| M2 Memory recall | Hybrid search FTS+vector SQLite (`memory/src/sqlite.rs`, `retrieval.rs`); tools memory_recall/store/forget; konsolidasi LLM per-turn (`consolidation.rs`) | Multi-stage retrieval (stage fts_early_return "reserved for future"); recall lintas-proyek; verifikasi rerank ter-wire |
| M3 Kompaksi | `compact_context` flag (trim + breadcrumb); hygiene retention 12h (`hygiene.rs`); budget eviction (`budget.rs`) | Summarization-based compaction (tidak ada ringkas riwayat saat overflow); session recap; event telemetri "terkompaksi" |
| M4 Delegasi | SubAgentSpawn (policy narrowing `ensure_no_escalation_beyond`, memory allowlist) di `runtime/src/subagent/`; tool `spawn_subagent` (depth-1); DelegateTool cost tracking | Fan-out paralel/DAG; delegation planning; hasil sub-agent → memory induk. Catatan: crate `spawn` hanyalah macro observability — bukan infra sub-agent |
| M5 Self-modify personality | Personality loading SOUL.md/IDENTITY.md/MEMORY.md (`agent/personality.rs`, read-only); AIEOS identity; pola proposal+approval SOP (`sop/procedural_memory.rs` + `POST /admin/sop/approve`) | Tool penulis personality (PersonalityEditor hanya komentar di `api_sections.rs:1024`); pipeline akumulasi instruksi; approval gate untuk identity/soul edit |
| M6 Self-eval | Crate `eval` (case/grader/runner/replay/observer) | Eval dipanggil oleh agent sendiri sebagai self-gate (live mode belum ada) |

## 2. Keputusan — Mekanisme yang Diadopsi (per sumber)

### F1 — Self-Writing Skills (dasar: SkillCreator vendored + pola eksternal)
- **Trigger**: LLM-decided via progressive disclosure (katalog name+description pre-load; Anthropic/Letta/OpenHands konvergen). JANGAN mulai dari keyword-trigger deterministic — tambah belakangan bila miss rate terbukti.
- **Validasi (eval gate)**: skill baru hanya komit setelah prosedur terbukti sukses ≥2 eksekusi dengan evidence quote verbatim (pola Voyager self-verification + claude-learns); komit sebagai **delta, bukan rewrite monolitik** (ACE: rewrite penuh menyebabkan context collapse, akurasi 66.7→57.1); counters helpful/harmful per skill.
- **Isolasi keamanan**: skill self-authored = **untrusted, scope sama dengan skill eksternal** (OWASP AST05: skill = file instruksi penuh, defense data-vs-instruksi tidak bekerja). Tidak boleh menaikkan permission, tidak boleh fetch URL eksternal tanpa pin content hash. Rule of Two (Meta) sebagai audit: loop yang menulis dan memakai skill sendiri tidak boleh juga pegang private data + privileged action sekaligus.
- **Lifecycle**: draft (`skills/_draft/`) → validated (≥N pakai tanpa friction) → promoted (katalog aktif) → deprecated (GC zero-use 28 hari; one-in-one-out budget katalog — tiap description membakar context sesi).
- **Versioning**: git-backed di data dir (pola Letta MemFS) — revert = aman.

### F2 — Memory Recall (dasar: memory vendored)
- **Tiga jalur injeksi** (insight lintas sumber; anti-pola = muat semua memori): (1) blok inti selalu-in-context (persona/preferensi, cap ukuran), (2) just-in-time file read on-demand, (3) search sebelum model call.
- **Pola tulis-baca Mem0**: add setelah respons (ekstrak fakta durable → dedup → embed), search sebelum request (multi-signal), scoping `user_id/agent_id/run_id` agar memori tak tercampur.
- **Sleep-time reflection**: refleksi background (pola Letta dreaming + sleep-time compute) — pas dengan closed loop ADR 0003 §3 yang sudah direncanakan.

### F3 — Kompaksi Sadar (dasar: hygiene/budget vendored)
- **Urutan murah→mahal** (wajib on-device): (1) masking/truncate output tool lama (gratis, JetBrains: sama efisien LLM summary di domain verbose), (2) threshold event count soft, (3) baru LLM summary.
- **Struktur ringkasan yang dipertahankan** (OpenHands Condenser, pola terlengkap): keep-first (preamble + kontrak Izin Dulu TIDAK PERNAH terkompasi), keep-last M turn verbatim, summarize middle dengan keputusan+kontrak+blocker, `forgotten_event_ids` untuk audit, event log asli tak pernah dimusnahkan (view saja yang dikompres, replayable).
- **Keputusan durable tidak tinggal di ringkasan** — ringkasan diketahui kehilangan detail; keputusan hidup di ledger/memory file (F5).

### F4 — Delegasi Sub-Agent (dasar: SubAgentSpawn vendored)
- **Star topology** (orchestrator → workers → hasil terstruktur balik). P2P/agent-teams eksplisit DITOLAK (overhead token, anti-pola industri untuk sequential work).
- **Agents-as-tools, bukan handoff**: sub-agent stateless via tool, manager pegang kontrol — semua aksi berbahaya tetap lewat Izin Dulu di manager. Handoff (transfer kontrol) ditunda.
- **Definisi deklaratif**: agent = data (TOML/struct: nama, tools allowlist, prompt), bukan kode — reuse crate konfigurasi yang ada.
- **Satu file = satu owner**; bila tak bisa, worktree isolation (pola Claude Code).
- **Hasil terstruktur** (serde schema) sebelum diterima manager; hasil sub-agent → memory induk (menutup gap yang ada).
- **Fan-out/DAG**: fase berikutnya, bukan F4 awal — prasyarat: task list dependency-aware + file locking.

### F5 — Self-Modify Personality (dasar: personality.rs read-only + pola proposal SOP)
- **Personality edit = procedural memory** (CoALA), bukan episodic — di-update saat perilaku berubah, bukan tiap pengalaman.
- **Klasifikasi otomasi** (pola governance): append kecil beratribusi ("From owner, 2026-12-01", satu observasi bukan aturan) = otomatis-aman; rewrite besar/reset/prune = **Izin Dulu wajib**. Semua aturan: multiple observasi sebelum dibuat (anti-overfit), cek konflik, size limit, version control.
- **Decision ledger** 5 field per aturan: Rule / Why / Evidence (dated, termasuk yang menentang) / Revisit-trigger (event observable, bukan kalender) / Status (provisional→active→revised→retired). Aturan retired tak dihapus — ditandai + successor.
- **Drift guard** (temuan terpenting riset): rollback SOUL.md saja TIDAK cukup — compositional drift + ratchet problem (identity hysteresis terukur) berarti memori/persona yang ditulis agent harus ikut diaudit saat revert. Edit = patch bisa di-diff (git), bukan rewrite.
- **Prune berkala** ala strands-coder: file personality punya cap baris; aturan digroup per tipe; sumber tiap aturan tercatat.

### F6 — Self-Eval Harness (dasar: crate eval vendored)
- Agent menjalankan eval gate pada output sendiri sebelum klaim selesai (runner live mode harus diimplementasikan — prasyarat F1 juga).
- Grader = crate eval yang sudah ada; self-eval TIDAK menurunkan G1-G8 gates (kontrak kriteria tetap).

## 3. Yang EKSPLISIT TIDAK Diambil

- **Keyword-trigger deterministic sebagai mekanisme utama** — jaga biaya tinggi; progressive disclosure cukup sampai terbukti.
- **P2P agent teams / full handoff** — overhead, eksperimental.
- **A2A protokol penuh (gRPC/JSON-RPC transport)** — on-device tidak butuh; ambil konsep task lifecycle-nya saja.
- **Muat semua memori tiap sesi** — anti-pola context rot (sumber: jddavenport patterns).
- **LLM rewrite penuh skill library / personality file** — context collapse (ACE).
- **Prompt cache-aware compaction** — kurang relevan on-device.
- **Fork format skill** — vendored sudah agentskills.io-compatible dengan standar 2025-2026 yang konvergen.

## 4. Konsekuensi & Prasyarat

1. **Urutan implementasi**: F6 (eval live mode, prasyarat F1) → F1 → F3 → F2 → F5 → F4 → (nanti) fan-out/DAG.
2. **Izin Dulu tetap pintu**: F4 sub-agent tidak bicara langsung ke user; F5 rewrite besar lewat approval; F1 skill auto-created lewat gate (pola proposal+approval SOP yang sudah ada bisa dipakai ulang).
3. **On-device murni** semua mekanisme — struktur data SQLite + Markdown + git di data dir, tanpa service eksternal.
4. **Legible & correctable**: semua yang dipelajari (skill, memori, aturan) bisa dilihat + diedit + dihapus owner.
5. **Runtime vendored pin 6c78ba5 tetap** — mekanisme baru masuk sebagai modul skeleton di lokasi kontrak (pola sama dengan D5-D7), bukan refactor upstream.
6. Spesifikasi kontrak per fase (F1..F6) masuk specs.md versi 1.2 sebelum kode apapun — konsisten aturan proyek.
7. Disk: verifikasi build skeleton baru mengikuti keputusan D5-D7 (CI-only sampai disk lega).

## 5. Risiko

| Risiko | Mitigasi |
|---|---|
| Compositional drift personality (akumulasi update lokal-masuk-akal) | Decision ledger + multiple-observation rule + revert dengan audit memori ikutan |
| Skill self-authored jadi injection vector | AST05 mitigasi: pin hash, no unpinned fetch, scope sama dengan skill eksternal, Rule of Two audit |
| Katalog skill membakar context (over-budgeting) | One-in-one-out budget + GC zero-use 28 hari + usage logging |
| Kompaksi menelan keputusan durable | Keputusan tinggal di ledger/memory file, tidak di ringkasan |
| Eval live mode implementasi berat | F6 = prasyarat semua; kalau disk memblok, jalur CI (keputusan D5-D7) |

## Referensi

- Gap analysis internal: transkrip riset GapAutonomy (bukti path per crate)
- Self-writing skills: Voyager https://arxiv.org/abs/2305.16291 · Anthropic Agent Skills https://www.anthropic.com/engineering/equipping-agents-for-the-real-world-with-agent-skills · skill-creator eval https://claude.com/resources/articles/improving-skill-creator-test-measure-and-refine-agent-skills · agentskills.io https://agentskills.io/specification · claude-learns https://github.com/Aitne-sh/claude-learns · Letta MemFS/dreaming https://docs.letta.com/concepts/memfs/index.md · OpenHands skills+monitoring https://docs.openhands.dev/overview/skills · ACE https://arxiv.org/abs/2510.04618 · AWM https://arxiv.org/abs/2409.07429 · OWASP AST05 https://owasp.org/www-project-agentic-skills-top-10/ast05 · Rule of Two https://ai.meta.com/blog/practical-ai-agent-security
- Delegation: OpenAI Agents https://openai.github.io/openai-agents-python/multi_agent/ · Claude agent-teams/worktrees https://code.claude.com/docs/en/agent-teams · A2A https://a2a-protocol.org/latest/specification/
- Recall: Letta memory blocks/archival/hierarki https://docs.letta.com/guides/core-concepts/memory/context-hierarchy · Claude memory tool https://docs.claude.com/en/docs/agents-and-tools/tool-use/memory-tool · Mem0 https://docs.mem0.ai/core-concepts/how-it-works + arXiv 2504.19413 · sleep-time compute https://arxiv.org/abs/2504.13171
- Kompaksi: threshold https://platform.claude.com/docs/en/build-with-claude/compaction-threshold · strategic https://platform.claude.com/docs/en/build-with-claude/compaction · OpenHands Condenser https://docs.openhands.dev/sdk/arch/condenser · JetBrains masking https://arxiv.org/html/2508.21433
- Self-modify: CoALA https://arxiv.org/abs/2309.02427 · Letta persona self-edit https://www.letta.com/blog/memory-blocks · strands-coder https://github.com/cagataycali/strands-coder/blob/main/SYSTEM_PROMPT.md · self.md https://self.md/concepts/self-updating-instructions · compositional drift https://arxiv.org/abs/2604.14717 · decision ledger https://suhailmohebi.com/notes/decision-ledgers/ · governance https://keats-ai.dev/library/self-modification-governance
