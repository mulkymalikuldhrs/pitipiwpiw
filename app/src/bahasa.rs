#![allow(dead_code)]
//! Dua bahasa UI: Indonesia (bawaan) dan Inggris. Semua teks antarmuka
//! melewati modul ini — tidak ada string Inggris/Indonesia yang tersebar di
//! rsx. Istilah persona (Gundukan, Pintu Pipipiw, Kandang, Izin Dulu, Denyut)
//! sengaja tidak diterjemahkan di versi Inggris: itu nama diri produk.

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Bahasa {
    #[default]
    Id,
    En,
}

impl Bahasa {
    pub fn dari_pref(v: Option<&str>) -> Self {
        match v {
            Some("en") => Self::En,
            _ => Self::Id,
        }
    }

    pub fn kode(self) -> &'static str {
        match self {
            Self::Id => "id",
            Self::En => "en",
        }
    }

    pub fn berikut(self) -> Self {
        match self {
            Self::Id => Self::En,
            Self::En => Self::Id,
        }
    }
}

pub struct Teks {
    pub buka_studio: &'static str,
    pub kembali: &'static str,
    pub mata_terpejam: &'static str,
    pub pintu_tak_terjangkau: &'static str,
    pub kandang_terkunci: &'static str,
    pub inti_penjelasan: &'static str,
    pub alamat_judul: &'static str,
    pub simpan_alamat: &'static str,
    pub nyamar: &'static str,
    pub fullscreen: &'static str,
    pub lepas_tempel: &'static str,
    pub mode_tempel: &'static str,
    pub tembus: &'static str,
    pub izin_dulu: &'static str,
    pub boleh: &'static str,
    pub jangan: &'static str,
    pub mengirim: &'static str,
    pub mcp_judul: &'static str,
    pub mcp_petunjuk: &'static str,
    pub mcp_simpan: &'static str,
    pub mcp_uji: &'static str,
    pub mcp_kosong: &'static str,
    pub mcp_memuat: &'static str,
    pub skills_judul: &'static str,
    pub plugin_judul: &'static str,
    pub katalog_kosong: &'static str,
    pub bahasa_label: &'static str,
    pub simpan_mcp_ok: &'static str,
    pub simpan_mcp_gagal: &'static str,
}

pub const ID: Teks = Teks {
    buka_studio: "Buka Studio",
    kembali: "Kembali ke Gundukan",
    mata_terpejam: "mata terpejam…",
    pintu_tak_terjangkau: "pintu tak terjangkau",
    kandang_terkunci: "kandang terkunci",
    inti_penjelasan: "si inti tidur di luar; jendela ini cuma mengintip lewat pintu.",
    alamat_judul: "Alamat layanan (loopback saja; CLI --pintu-url / --kandang-url menang atas file)",
    simpan_alamat: "Simpan alamat",
    nyamar: "gundukan nyamar sampai di-hover",
    fullscreen: "tetap di atas saat fullscreen",
    lepas_tempel: "Lepas Tempel",
    mode_tempel: "Mode Tempel",
    tembus: "Mode Tembus",
    izin_dulu: "IZIN DULU",
    boleh: "Boleh",
    jangan: "Jangan",
    mengirim: "mengirim keputusan…",
    mcp_judul: "Server MCP",
    mcp_petunjuk: "Satu objek JSON per server: nama, perintah, args. Disimpan di mcp.json; uji = initialize + tools/list (10 dtk).",
    mcp_simpan: "Simpan MCP",
    mcp_uji: "Uji sambungan",
    mcp_kosong: "belum ada server MCP",
    mcp_memuat: "menyambung…",
    skills_judul: "Skills terpasang",
    plugin_judul: "Plugin terpasang",
    katalog_kosong: "belum ada",
    bahasa_label: "Bahasa",
    simpan_mcp_ok: "mcp.json tersimpan",
    simpan_mcp_gagal: "mcp.json gagal disimpan",
};

pub const EN: Teks = Teks {
    buka_studio: "Open Studio",
    kembali: "Back to Pill",
    mata_terpejam: "eyes closed…",
    pintu_tak_terjangkau: "door unreachable",
    kandang_terkunci: "Kandang locked",
    inti_penjelasan: "the core sleeps outside; this window only peeks through the door.",
    alamat_judul: "Service addresses (loopback only; CLI --pintu-url / --kandang-url beats the file)",
    simpan_alamat: "Save addresses",
    nyamar: "pill hides until hovered",
    fullscreen: "stay on top in fullscreen",
    lepas_tempel: "Detach",
    mode_tempel: "Attach mode",
    tembus: "Click-through",
    izin_dulu: "PERMISSION",
    boleh: "Allow",
    jangan: "Deny",
    mengirim: "sending decision…",
    mcp_judul: "MCP servers",
    mcp_petunjuk: "One JSON object per server: nama, perintah, args. Saved to mcp.json; test = initialize + tools/list (10 s).",
    mcp_simpan: "Save MCP",
    mcp_uji: "Test connection",
    mcp_kosong: "no MCP servers yet",
    mcp_memuat: "connecting…",
    skills_judul: "Installed skills",
    plugin_judul: "Installed plugins",
    katalog_kosong: "none yet",
    bahasa_label: "Language",
    simpan_mcp_ok: "mcp.json saved",
    simpan_mcp_gagal: "failed to save mcp.json",
};

pub fn teks(b: Bahasa) -> &'static Teks {
    match b {
        Bahasa::Id => &ID,
        Bahasa::En => &EN,
    }
}

/// Label dinamis yang butuh angka/argumen.
pub fn tembus_aktif(b: Bahasa, dtk: u64) -> String {
    match b {
        Bahasa::Id => format!("Tembus aktif · {dtk} dtk"),
        Bahasa::En => format!("Click-through on · {dtk} s"),
    }
}

pub fn aksi(b: Bahasa, a: &str) -> String {
    match b {
        Bahasa::Id => format!("aksi: {a}"),
        Bahasa::En => format!("action: {a}"),
    }
}

pub fn hash_tempo(b: Bahasa, hash: &str, tempo: &str) -> String {
    match b {
        Bahasa::Id => format!("hash: {hash} · tempo: {tempo}"),
        Bahasa::En => format!("hash: {hash} · expiry: {tempo}"),
    }
}

pub fn mcp_terhubung(b: Bahasa, nama: &str, n: usize) -> String {
    match b {
        Bahasa::Id => format!("{nama}: {n} tool"),
        Bahasa::En => format!("{nama}: {n} tools"),
    }
}

pub fn mcp_gagal(b: Bahasa, nama: &str, e: &str) -> String {
    match b {
        Bahasa::Id => format!("{nama}: gagal — {e}"),
        Bahasa::En => format!("{nama}: failed — {e}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pref_dan_kode() {
        assert_eq!(Bahasa::dari_pref(Some("en")), Bahasa::En);
        assert_eq!(Bahasa::dari_pref(Some("id")), Bahasa::Id);
        assert_eq!(Bahasa::dari_pref(None), Bahasa::Id);
        assert_eq!(Bahasa::Id.berikut(), Bahasa::En);
        assert_eq!(Bahasa::En.berikut(), Bahasa::Id);
        assert_eq!(teks(Bahasa::En).boleh, "Allow");
    }
}
