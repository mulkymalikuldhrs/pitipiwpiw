//! PITIPIWPIW — jendela utama. Dioxus 0.7.5 desktop.
//! Arsitektur: docs/architecture.md — UI bicara REST saja, tidak pernah memeluk inti.
//!
//! Fase E2 (kontrak specs.md §6.2a): popup Izin Dulu satu-window — dirender
//! di dalam window pill yang sama (morph 320×48 → 320×168 via SetWindowRgn).
//! TIDAK ADA new_window / VirtualDom kedua / launch kedua.

mod alamat;
mod denyut;
mod gateway;
mod overlay;
mod prefs;
mod theme;

use dioxus::prelude::*;
use gateway::{GatewayClient, KandangClient};
use theme::{DARK_WARM_MONO, base_style};

/// Durasi Mode Tembus sebelum pulih sendiri (detik).
const TEMBUS_DETIK: u64 = 10;

fn main() {
    tracing_subscriber::fmt().init();
    launch(App);
}

/// Fase siklus pill (kontrak specs.md §6.2a). Pemegang kebenaran = signal
/// Dioxus di komponen pill — BUKAN GundukanState FFI.
#[derive(Debug, Clone, PartialEq, Default)]
enum GundukanFase {
    #[default]
    Idle,
    Working,
    Waiting,
    Done,
    Error,
}

/// Satu approval pending dari Kandang (kontrak design.md §5.7 / specs §3.7).
#[derive(Debug, Clone, PartialEq)]
struct Approval {
    id: String,
    target: String,
    action: String,
    hash: String, // 8 char pertama params_hash — bukan "izinkan semuanya"
    expires_at: String,
}

impl Approval {
    fn from_json(v: &serde_json::Value) -> Option<Self> {
        let s = |k: &str| {
            v.get(k)
                .and_then(|x| x.as_str())
                .unwrap_or_default()
                .to_string()
        };
        // AuditSecurity: id adalah satu-satunya bagian yang masuk URL path.
        // Entri tanpa id sah (kosong / karakter path) tidak boleh pernah
        // sampai ke UI — kalau sampai, popup macet dan Boleh/Jangan sama-sama
        // gagal dengan pesan "id tak valid".
        let id = s("id");
        if !crate::gateway::is_valid_id(&id) {
            return None;
        }
        Some(Self {
            id,
            target: s("target"),
            action: s("action"),
            hash: s("params_hash").chars().take(8).collect(),
            expires_at: s("expires_at"),
        })
    }
}

/// Komponen ApprovalPopup (design.md §5.7): target + action + hash 8-char,
/// tempo ringkas, tombol Boleh (primary) / Jangan (secondary). Tanpa emoji,
/// tanpa gradient, motion = feedback saja.
#[component]
fn ApprovalPopup(approval: Approval, mut on_decide: Signal<Option<(String, bool)>>) -> Element {
    let t = DARK_WARM_MONO;
    // None = belum dikirim; Some((id, true)) = Boleh; Some((id, false)) = Jangan.
    let kirim = on_decide();
    let loading = kirim.is_some();
    let boleh_style = format!(
        "background:{};color:{};border:none;border-radius:6px;padding:8px 16px;font-weight:600;cursor:pointer;flex:1;opacity:{};",
        t.accent,
        t.bg,
        if loading { "0.4" } else { "1" }
    );
    let jangan_style = format!(
        "background:transparent;color:{};border:1px solid {};border-radius:6px;padding:8px 16px;cursor:pointer;flex:1;opacity:{};",
        t.fg,
        t.border,
        if loading { "0.4" } else { "1" }
    );
    rsx! {
        div {
            style: "background:{t.surface};border:1px solid {t.border};border-radius:8px;padding:12px 14px;display:flex;flex-direction:column;gap:4px;",
            div { style: "font-size:12px;color:{t.muted};text-transform:uppercase;letter-spacing:1px;", "IZIN DULU" }
            div {
                style: "font-size:14px;font-weight:600;color:{t.fg};white-space:nowrap;overflow:hidden;text-overflow:ellipsis;",
                "{approval.target}"
            }
            div { style: "font-size:12px;color:{t.fg};", "aksi: {approval.action}" }
            div {
                style: "font-size:12px;color:{t.muted};font-family:ui-monospace,monospace;",
                "hash: {approval.hash} · tempo: {approval.expires_at}"
            }
            div { style: "display:flex;gap:8px;margin-top:6px;",
                button {
                    style: "{boleh_style}",
                    disabled: loading,
                    onclick: {
                        let id = approval.id.clone();
                        move |_| on_decide.set(Some((id.clone(), true)))
                    },
                    "Boleh"
                }
                button {
                    style: "{jangan_style}",
                    disabled: loading,
                    onclick: {
                        let id = approval.id.clone();
                        move |_| on_decide.set(Some((id.clone(), false)))
                    },
                    "Jangan"
                }
            }
            if loading {
                div { style: "font-size:12px;color:{t.muted};", "mengirim keputusan…" }
            }
        }
    }
}

#[component]
fn App() -> Element {
    let t = DARK_WARM_MONO;
    let mut health = use_signal(|| "mata terpejam…".to_string());
    let mut status_color = use_signal(|| t.muted);

    // E2g: fase pill — pemegang kebenaran signal Dioxus.
    let mut fase = use_signal(GundukanFase::default);
    // Approval pending dari Kandang (E2e mengisi; None = tidak ada).
    let mut approval = use_signal(|| None::<Approval>);
    // Keputusan yang dikirim (None = idle; Some(true/false) = loading).
    // (id yang ditampilkan, setuju?) — id ikut dikirim agar keputusan tidak
    // pernah tertukar dengan approval yang muncul belakangan (TOCTOU).
    let mut keputusan = use_signal(|| None::<(String, bool)>);
    // Pesan error persona 2 detik (design.md §5.7) sebelum balik Idle.
    let mut pesan_error = use_signal(|| None::<String>);

    // E-vis tahap 2: mode idle pill, persist lokal (prefs.rs). Muat sekali
    // saat attach; toggle user → set_idle_mode + save.
    let mut mode_idle = use_signal(prefs::GundukanPrefs::load);

    // E1: jendela utama morph jadi Gundukan (pill top-center). E2: popup
    // dirender di window yang sama — morph region 320×48 ↔ 320×168.
    let mut gundukan = use_signal(|| None::<std::sync::Arc<overlay::GundukanState>>);
    // Mode Tempel: pill selalu di atas (attach menyalakannya). Tombol melepas
    // atau memasang topmost; state UI mengikuti apa yang dipasang.
    let mut topmost = use_signal(|| true);
    // Mode Tembus: click-through singkat. Window yang menembus mouse tidak
    // bisa diklik untuk mematikan diri sendiri, jadi durasinya tetap dan
    // revert otomatis adalah satu-satunya jalan keluar.
    let mut tembus = use_signal(|| false);
    // Alamat layanan: CLI > config > bawaan. Signal dipakai coroutine, jadi
    // Simpan di UI berlaku tanpa restart; teks error ditampilkan apa adanya.
    let awal = alamat::resolve(
        &mode_idle.peek(),
        &std::env::args().skip(1).collect::<Vec<_>>(),
    );
    let mut alamat = use_signal(|| awal.0);
    let mut alamat_error = use_signal(|| awal.1.join(" · "));
    let mut pintu_edit = use_signal(|| alamat.peek().pintu.clone());
    let mut kandang_edit = use_signal(|| alamat.peek().kandang.clone());
    let window = dioxus::desktop::use_window();
    use_hook(move || {
        let (tx, rx) = std::sync::mpsc::channel::<()>();
        // Kontrak specs.md §6.2a: klik pill = set_minimized(false) LALU
        // set_focus() — set_focus saja tidak un-minimize.
        let main_window = window.window.clone();
        std::thread::spawn(move || {
            while rx.recv().is_ok() {
                // Denyut v0: klik pill = sinyal accept (ADR 0003 §3). Kategori
                // "cek_napas" — pill saat ini membawa status Cek Napas/izin.
                denyut::catat(denyut::Sinyal::Klik, "cek_napas", "");
                main_window.set_minimized(false);
                main_window.set_focus();
            }
        });
        let state = overlay::Gundukan::attach(&window.window, tx);
        // E-vis tahap 2: terapkan mode tersimpan (load di signal mode_idle).
        state.set_idle_mode(mode_idle.peek().idle_mode());
        gundukan.set(Some(state));
    });

    // Handle kedua untuk tombol Mode Tempel; `window` di atas sudah dimiliki
    // closure use_hook.
    let window_tempel = dioxus::desktop::use_window();

    // Morph popup (kontrak langkah 6): pill 320×48 → 320×168 saat popup
    // muncul; kembali 48 saat popup tutup. Region bukan ukuran — window
    // tidak resize, cuma clip area terlihat.
    use_effect(move || {
        let buka = fase() == GundukanFase::Waiting && approval().is_some();
        if let Some(g) = gundukan() {
            let hwnd = g.hwnd();
            std::thread::spawn(move || {
                overlay::set_pill_morph(hwnd, buka);
            });
        }
    });

    // Cek Napas: ping Pintu Pipipiw tiap 5 detik; alamat mengikuti signal
    // (CLI/config/UI), klien dibangun ulang hanya saat alamat berubah.
    use_coroutine(move |_: UnboundedReceiver<()>| async move {
        let mut klien: Option<(String, GatewayClient)> = None;
        loop {
            let url = alamat().pintu;
            if klien.as_ref().map(|(u, _)| u != &url).unwrap_or(true) {
                klien = Some((url.clone(), GatewayClient::new(&url)));
            }
            let client = &klien.as_ref().expect("klien baru dipasang").1;
            // Gate fullscreen: pill diam saat user presentasi/game d3d.
            // Kecuali user pilih "tetap di atas" (prefs.fullscreen_stay).
            if overlay::fullscreen_active() && !mode_idle.peek().fullscreen_stay {
                if let Some(g) = gundukan() {
                    g.set_visible(false);
                }
            } else if let Some(g) = gundukan()
                && !g.is_visible()
            {
                g.set_visible(true);
            }
            match client.health().await {
                Ok(h) => {
                    health.set(format!("{:?} v{}", h.status, h.version));
                    status_color.set(match h.status {
                        gateway::HealthStatus::Healthy => t.success,
                        gateway::HealthStatus::Degraded => t.warning,
                        gateway::HealthStatus::Unhealthy => t.error,
                    });
                }
                Err(_) => {
                    // Pintu tak terjangkau: si inti mungkin tidur. Jangan panik, ulang nanti.
                    health.set("pintu tak terjangkau".to_string());
                    status_color.set(t.error);
                }
            }
            tokio::time::sleep(std::time::Duration::from_secs(5)).await;
        }
    });

    // E2e: loop polling approval TERPISAH dari Cek Napas — kegagalan
    // Kandang tidak boleh merusak indikator napas Pintu Pipipiw.
    // Tanpa token = status "kandang terkunci", tanpa panic (ADR 0002 §3.2).
    let mut kandang_status = use_signal(String::new);
    use_coroutine(move |_: UnboundedReceiver<()>| async move {
        // Satu klien untuk seluruh umur coroutine: `Client::build` tiap 5 dtk
        // membuang connection pool dan TLS setup percuma (AuditPerformance).
        // Token dibaca sekali — env proses tidak berubah saat runtime.
        // Alamat mengikuti signal; klien dibangun ulang hanya saat berubah.
        let token = std::env::var("KANDANG_HUB_TOKEN")
            .ok()
            .filter(|s| !s.is_empty());
        let mut klien: Option<(String, KandangClient)> = None;
        loop {
            tokio::time::sleep(std::time::Duration::from_secs(5)).await;
            let Some(_) = token.as_ref() else {
                kandang_status.set("kandang terkunci".to_string());
                continue;
            };
            let url = alamat().kandang;
            if klien.as_ref().map(|(u, _)| u != &url).unwrap_or(true) {
                klien = Some((url.clone(), KandangClient::new(&url)));
            }
            match klien
                .as_ref()
                .expect("klien baru dipasang")
                .1
                .approvals_pending()
                .await
            {
                Ok(v) => {
                    kandang_status.set(String::new());
                    // Endpoint mengembalikan daftar approval pending.
                    let list = match v {
                        serde_json::Value::Array(a) => a,
                        serde_json::Value::Object(_) => v
                            .get("approvals")
                            .and_then(|x| x.as_array())
                            .cloned()
                            .unwrap_or_default(),
                        _ => Vec::new(),
                    };
                    approval.set(list.iter().find_map(Approval::from_json));
                    if approval().is_some() && fase() != GundukanFase::Error {
                        fase.set(GundukanFase::Waiting);
                    }
                }
                Err(_) => {
                    kandang_status.set("kandang terkunci".to_string());
                }
            }
        }
    });

    // E2g: keputusan dikirim saat user menekan tombol; hasil error → pesan
    // persona 2 detik → Idle (design.md §5.7).
    use_coroutine(move |_: UnboundedReceiver<()>| async move {
        let mut slot: Option<Approval> = None;
        let mut isi: Option<(String, bool)> = None;
        loop {
            tokio::time::sleep(std::time::Duration::from_millis(200)).await;
            if isi.is_none() {
                isi = keputusan();
                if isi.is_some() {
                    slot = approval();
                    fase.set(GundukanFase::Working);
                }
                continue;
            }
            // Keputusan sudah terkirim: proses sekali, lalu tunggu selesai.
            let (Some(a), Some((id_tampil, boleh))) = (slot.clone(), isi.clone()) else {
                isi = None;
                continue;
            };
            // Keputusan hanya sah untuk approval yang benar-benar tampil saat
            // tombol ditekan; polling 5 dtk bisa menukar entri di antaranya.
            if a.id != id_tampil {
                keputusan.set(None);
                isi = None;
                continue;
            }
            let client = KandangClient::new(&alamat().kandang);
            // Denyut v0 (ADR 0003 §3): keputusan pill = label implisit.
            // Boleh = Klik (accept); Jangan = Dismiss ("not now"). Konteks =
            // hash approval 8-char, tanpa secrets.
            let hasil = if boleh {
                denyut::catat(denyut::Sinyal::Klik, "izin_dulu", &a.hash);
                client.approve(&a.id).await
            } else {
                denyut::catat(denyut::Sinyal::Dismiss, "izin_dulu", &a.hash);
                client.deny(&a.id, "pemilik menolak lewat pill").await
            };
            match hasil {
                Ok(()) => {
                    fase.set(GundukanFase::Done);
                    approval.set(None);
                    keputusan.set(None);
                    isi = None;
                    slot = None;
                    // Done singkat, balik Idle.
                    tokio::time::sleep(std::time::Duration::from_millis(800)).await;
                    fase.set(GundukanFase::Idle);
                }
                Err(e) => {
                    // Persona 2 detik, lalu popup kembali bila approval masih
                    // pending: kirim ulang tidak perlu menunggu polling 5 dtk.
                    fase.set(GundukanFase::Error);
                    pesan_error.set(Some(e.pesan()));
                    tokio::time::sleep(std::time::Duration::from_secs(2)).await;
                    pesan_error.set(None);
                    keputusan.set(None);
                    isi = None;
                    slot = None;
                    if e.masih_berlaku() && approval().is_some() {
                        fase.set(GundukanFase::Waiting);
                    } else {
                        approval.set(None);
                        fase.set(GundukanFase::Idle);
                    }
                }
            }
        }
    });

    // E2d: pill hilang saat jendela utama visible (ADR 0003 baris 37).
    // Poll 500ms IsWindowVisible di thread ringan, panggil set_pill_visible.
    // E-vis: mode idle dibaca dari state (default Clock; StripInvis menyusul
    // konfigurasi user fase lanjutan) — strip 2px tak terlihat saat sembunyi.
    use_hook(move || {
        let Some(g) = gundukan.peek().cloned() else {
            return;
        };
        std::thread::spawn(move || {
            loop {
                std::thread::sleep(std::time::Duration::from_millis(500));
                overlay::sync_pill_dengan_main(g.hwnd(), g.idle_mode());
            }
        });
    });

    let buka_popup = fase() == GundukanFase::Waiting && approval().is_some();
    rsx! {
        div {
            style: "{base_style(&t)}",
            h1 { style: "font-size:24px;font-weight:600;margin:0 0 16px;", "PITIPIWPIW" }
            div {
                style: "display:flex;align-items:center;gap:8px;margin-bottom:8px;",
                span {
                    style: "width:8px;height:8px;border-radius:50%;background:{status_color};",
                    "aria-hidden": "true"
                }
                span { style: "color:{t.muted};font-size:12px;", "{health}" }
                if !kandang_status().is_empty() {
                    span { style: "color:{t.muted};font-size:12px;", "· {kandang_status}" }
                }
            }
            p { style: "color:{t.muted};font-size:12px;", "si inti tidur di luar; jendela ini cuma mengintip lewat pintu." }
            div {
                style: "margin-top:12px;padding:12px;border:1px solid {t.border};border-radius:8px;",
                div {
                    style: "font-size:12px;color:{t.muted};margin-bottom:8px;",
                    "Alamat layanan (loopback saja; CLI --pintu-url / --kandang-url menang atas file)"
                }
                label {
                    style: "display:flex;align-items:center;gap:8px;font-size:12px;color:{t.fg};margin-bottom:6px;",
                    "Pintu Pipipiw"
                    input {
                        style: "flex:1;background:{t.surface};color:{t.fg};border:1px solid {t.border};border-radius:6px;padding:6px 8px;font:12px ui-monospace,monospace;",
                        value: "{pintu_edit}",
                        oninput: move |e| pintu_edit.set(e.value()),
                    }
                }
                label {
                    style: "display:flex;align-items:center;gap:8px;font-size:12px;color:{t.fg};margin-bottom:6px;",
                    "Kandang"
                    input {
                        style: "flex:1;background:{t.surface};color:{t.fg};border:1px solid {t.border};border-radius:6px;padding:6px 8px;font:12px ui-monospace,monospace;",
                        value: "{kandang_edit}",
                        oninput: move |e| kandang_edit.set(e.value()),
                    }
                }
                button {
                    style: "background:{t.accent};color:{t.bg};border:none;border-radius:6px;padding:6px 14px;font-weight:600;cursor:pointer;",
                    onclick: move |_| {
                        let p = pintu_edit();
                        let k = kandang_edit();
                        let hasil = alamat::validasi(&p).and_then(|p| alamat::validasi(&k).map(|k| (p, k)));
                        match hasil {
                            Ok((p, k)) => {
                                alamat.set(alamat::Alamat { pintu: p.clone(), kandang: k.clone() });
                                alamat_error.set(String::new());
                                let mut prefs = mode_idle.write();
                                prefs.pintu_url = Some(p);
                                prefs.kandang_url = Some(k);
                                prefs.save();
                            }
                            Err(e) => alamat_error.set(e),
                        }
                    },
                    "Simpan alamat"
                }
                if !alamat_error().is_empty() {
                    div {
                        style: "font-size:12px;color:{t.error};margin-top:6px;",
                        "{alamat_error}"
                    }
                }
            }
            // E-vis tahap 2: pilih mode idle Gundukan; persist ke disk.
            {
                let strip = mode_idle.read().idle_mode() == overlay::IdleMode::StripInvis;
                rsx! {
                    label {
                        style: "display:flex;align-items:center;gap:8px;font-size:12px;color:{t.fg};cursor:pointer;user-select:none;",
                        input {
                            r#type: "checkbox",
                            checked: strip,
                            onclick: move |_| {
                                let m = if strip { overlay::IdleMode::Clock } else { overlay::IdleMode::StripInvis };
                                mode_idle.write().set_idle_mode(m);
                                mode_idle.peek().save();
                                if let Some(g) = gundukan() {
                                    g.set_idle_mode(m);
                                }
                            },
                        }
                        "gundukan nyamar sampai di-hover"
                    }
                }
            }
            {
                let stay = mode_idle.read().fullscreen_stay;
                rsx! {
                    label {
                        style: "display:flex;align-items:center;gap:8px;font-size:12px;color:{t.fg};cursor:pointer;user-select:none;",
                        input {
                            r#type: "checkbox",
                            checked: stay,
                            onclick: move |_| {
                                mode_idle.write().fullscreen_stay = !stay;
                                mode_idle.peek().save();
                            },
                        }
                        "tetap di atas saat fullscreen"
                    }
                }
            }
            button {
                style: "background:{t.accent};color:{t.bg};border:none;border-radius:6px;padding:8px 16px;font-weight:600;cursor:pointer;",
                onclick: move |_| {
                    overlay::toggle_always_on_top(&window_tempel.window);
                    topmost.toggle();
                },
                if topmost() { "Lepas Tempel" } else { "Mode Tempel" }
            }
            {
                let aktif = tembus();
                let label = if aktif {
                    format!("Tembus aktif · {} dtk", TEMBUS_DETIK)
                } else {
                    "Mode Tembus".to_string()
                };
                let w = window_tempel.clone();
                rsx! {
                    button {
                        style: "background:transparent;color:{t.fg};border:1px solid {t.border};border-radius:6px;padding:8px 16px;font-weight:600;margin-top:8px;",
                        disabled: aktif,
                        onclick: move |_| {
                            if tembus() {
                                return;
                            }
                            let w = w.clone();
                            tembus.set(true);
                            overlay::set_clickthrough(&w.window, true);
                            spawn(async move {
                                tokio::time::sleep(std::time::Duration::from_secs(TEMBUS_DETIK)).await;
                                overlay::set_clickthrough(&w.window, false);
                                tembus.set(false);
                            });
                        },
                        "{label}"
                    }
                }
            }
            // E2g: popup dirender DI DALAM window pill (satu-window).
            if buka_popup {
                if let Some(a) = approval() {
                    ApprovalPopup {
                        approval: a,
                        on_decide: keputusan,
                    }
                }
            } else if let Some(p) = pesan_error() {
                div {
                    style: "font-size:12px;color:{t.error};border:1px solid {t.error};border-radius:8px;padding:8px 14px;margin-top:8px;",
                    "{p}"
                }
            }
        }
    }
}
