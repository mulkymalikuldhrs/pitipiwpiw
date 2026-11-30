//! PITIPIWPIW — jendela utama. Dioxus 0.7.5 desktop.
//! Arsitektur: docs/architecture.md — UI bicara REST saja, tidak pernah memeluk inti.

mod gateway;
mod overlay;
mod theme;

use dioxus::prelude::*;
use gateway::GatewayClient;
use theme::{DARK_WARM_MONO, base_style};

fn main() {
    tracing_subscriber::fmt().init();
    launch(App);
}

#[component]
fn App() -> Element {
    let t = DARK_WARM_MONO;
    let mut health = use_signal(|| "matahun terpejam…".to_string());
    let mut status_color = use_signal(|| t.muted);

    // E1: jendela utama morph jadi Gundukan (pill top-center). Klik pill
    // dari thread hit-test diterima di sini; E2: window pill terpisah.
    let mut gundukan = use_signal(|| None::<std::sync::Arc<overlay::GundukanState>>);
    let window = dioxus::desktop::use_window();
    use_hook(move || {
        let (tx, rx) = std::sync::mpsc::channel::<()>();
        // Clicks dikonsumsi di thread polos: tao Window (Arc) Send — set_focus
        // aman lintas thread. Window pill selalu visible; klik = fokus ulang
        // (E2: restore penuh via set_minimized(false) + set_focus, lihat
        // specs.md §6.2a — set_focus saja tidak un-minimize).
        let main_window = window.window.clone();
        std::thread::spawn(move || {
            while rx.recv().is_ok() {
                // SetWindowRgn hidden strip tetap kena hit-test; gate visible
                // di GundukanState mencegah klik hantu. Cukup fokuskan.
                main_window.set_focus();
            }
        });
        let state = overlay::Gundukan::attach(&window.window, tx);
        gundukan.set(Some(state));
    });

    // Cek Napas: ping Pintu Pipipiw tiap 5 detik; URL pindah ke config saat tab konfigurasi.
    use_coroutine(move |_: UnboundedReceiver<()>| async move {
        let client = GatewayClient::new("http://127.0.0.1:42617");
        loop {
            // Gate fullscreen: pill diam saat user presentasi/game d3d.
            if overlay::fullscreen_active() {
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

    rsx! {
        div {
            style: "{base_style(&t)}",
            h1 { style: "font-size:24px;font-weight:600;margin:0 0 16px;", "PITIPIWPIW" }
            div {
                style: "display:flex;align-items:center;gap:8px;margin-bottom:8px;",
                span {
                    style: "width:8px;height:8px;border-radius:50%;background:{status_color};",
                    "aria-label": "napas pintu"
                }
                span { style: "color:{t.muted};font-size:12px;", "{health}" }
            }
            p { style: "color:{t.muted};font-size:12px;", "si inti tidur di luar; jendela ini cuma mengintip lewat pintu." }
            button {
                style: "background:{t.accent};color:{t.bg};border:none;border-radius:6px;padding:8px 16px;font-weight:600;cursor:pointer;",
                onclick: move |_| {
                    // Mode Tempel butuh window handle; aktif saat window terekspos ke component.
                },
                "Mode Tempel"
            }
        }
    }
}
