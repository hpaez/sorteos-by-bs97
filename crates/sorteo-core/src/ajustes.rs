//! Configuración del sorteo. Se guarda como JSON con los mismos nombres de campo
//! que la versión C# (PascalCase y enums como números), así los ajustes guardados
//! por la versión 2.1 se leen sin perder nada.

use serde::{Deserialize, Serialize};

/// Quién puede participar.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(from = "i64", into = "i64")]
pub enum EntryMode {
    /// Quien escribió en el chat dentro de la ventana de minutos.
    #[default]
    Active,
    /// Solo quien escribe la palabra clave con las inscripciones abiertas.
    Keyword,
}

impl From<i64> for EntryMode {
    fn from(v: i64) -> Self {
        if v == 1 { Self::Keyword } else { Self::Active }
    }
}

impl From<EntryMode> for i64 {
    fn from(v: EntryMode) -> Self {
        match v {
            EntryMode::Active => 0,
            EntryMode::Keyword => 1,
        }
    }
}

/// Cómo se entregan los premios. Los números se mantienen por compatibilidad con ajustes guardados.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(from = "i64", into = "i64")]
pub enum DistMode {
    /// Una sola persona se lleva todos los premios.
    #[default]
    Single,
    /// Cada premio a una persona distinta, misma probabilidad.
    Normal,
    /// Paritario: nadie recibe más de un premio de diferencia.
    Even,
    /// Caótico: cada premio se sortea por separado y se puede repetir ganador.
    Chaotic,
    /// Sesgado: ganadores distintos, con más boletos para quien participa más en el chat.
    Biased,
}

impl From<i64> for DistMode {
    /// Un número desconocido (ajustes corruptos o de una versión futura) vuelve a Single.
    fn from(v: i64) -> Self {
        match v {
            1 => Self::Normal,
            2 => Self::Even,
            3 => Self::Chaotic,
            4 => Self::Biased,
            _ => Self::Single,
        }
    }
}

impl From<DistMode> for i64 {
    fn from(v: DistMode) -> Self {
        match v {
            DistMode::Single => 0,
            DistMode::Normal => 1,
            DistMode::Even => 2,
            DistMode::Chaotic => 3,
            DistMode::Biased => 4,
        }
    }
}

/// Palabra clave que se sugiere la primera vez. El streamer puede usar cualquier otra.
pub const DEFAULT_KEYWORD: &str = "!sorteo";
/// Máximo de premios por sorteo.
pub const MAX_PRIZES: u32 = 50;
/// Máximo multiplicador de la suerte de subs.
pub const MAX_LUCK: u32 = 10;

/// Configuración del sorteo, en `%AppData%\SorteosByBS97\settings.json`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase", default)]
pub struct Settings {
    pub channel: String,
    pub entry: EntryMode,
    /// Minutos de actividad que cuentan. 0 = todo el stream.
    pub window_min: u32,
    pub keyword: String,
    /// La palabra clave cuenta en cualquier parte del mensaje, no solo al inicio.
    pub keyword_anywhere: bool,
    pub prizes: u32,
    /// Nombres de los premios, uno por línea (puede haber menos que premios).
    pub prize_names: String,
    pub dist: DistMode,
    /// Solo para leer ajustes de la versión 1 ("Repartir" + "permitir repetir" = Caótico).
    #[serde(skip_serializing)]
    pub repeat: bool,
    /// Multiplicador de boletos para subs (1 a 10).
    pub luck: u32,
    pub subs_only: bool,
    pub no_mods: bool,
    pub no_owner: bool,
    pub exclude_prev: bool,
    /// Incluir a quienes están en la lista de Twitch aunque no escriban (requiere iniciar sesión).
    pub include_viewers: bool,
    /// Segundos que tiene el ganador para escribir. 0 = sin límite.
    pub respond_sec: u32,
    /// El bot anuncia la palabra clave y a los ganadores en el chat.
    pub announce: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            channel: String::new(),
            entry: EntryMode::Active,
            window_min: 10,
            keyword: DEFAULT_KEYWORD.to_owned(),
            keyword_anywhere: false,
            prizes: 1,
            prize_names: String::new(),
            dist: DistMode::Single,
            repeat: false,
            luck: 1,
            subs_only: false,
            no_mods: false,
            no_owner: true,
            exclude_prev: false,
            include_viewers: true,
            respond_sec: 60,
            announce: true,
        }
    }
}

impl Settings {
    /// Corrige valores fuera de rango y migra ajustes de versiones anteriores.
    /// Se llama siempre después de leer el archivo.
    pub fn normalize(&mut self) {
        if self.repeat && self.dist == DistMode::Normal {
            self.dist = DistMode::Chaotic;
        }
        self.repeat = false;
        self.prizes = self.prizes.clamp(1, MAX_PRIZES);
        self.luck = self.luck.clamp(1, MAX_LUCK);
        let kw = self.keyword.trim();
        self.keyword = if kw.is_empty() {
            DEFAULT_KEYWORD.to_owned()
        } else {
            kw.to_owned()
        };
    }

    /// Nombres de premios escritos por el streamer, sin líneas vacías.
    pub fn custom_prize_names(&self) -> Vec<String> {
        self.prize_names
            .lines()
            .map(str::trim)
            .filter(|l| !l.is_empty())
            .map(str::to_owned)
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lee_ajustes_de_la_version_csharp() {
        // Así los escribe JavaScriptSerializer en la versión 2.1 (con ClientId, que ya no se usa).
        let json = r#"{"Channel":"bassote97","Entry":1,"WindowMin":15,"Keyword":"!yo","Prizes":3,
            "PrizeNames":"Juego\nSub","Dist":2,"Repeat":false,"Luck":2,"SubsOnly":true,"NoMods":true,
            "NoOwner":false,"ExcludePrev":true,"IncludeViewers":false,"RespondSec":120,"ClientId":"abc"}"#;
        let s: Settings = serde_json::from_str(json).unwrap();
        assert_eq!(s.channel, "bassote97");
        assert_eq!(s.entry, EntryMode::Keyword);
        assert_eq!(s.window_min, 15);
        assert_eq!(s.keyword, "!yo");
        assert_eq!(s.dist, DistMode::Even);
        assert_eq!((s.prizes, s.luck, s.respond_sec), (3, 2, 120));
        assert!(s.subs_only && s.no_mods && s.exclude_prev && !s.no_owner && !s.include_viewers);
        assert_eq!(s.custom_prize_names(), vec!["Juego", "Sub"]);
        // Campos nuevos que la versión C# no tenía: toman su valor por defecto.
        assert!(!s.keyword_anywhere && s.announce);
    }

    #[test]
    fn campos_que_faltan_toman_el_valor_por_defecto() {
        let s: Settings = serde_json::from_str(r#"{"Channel":"x"}"#).unwrap();
        assert_eq!(
            s,
            Settings {
                channel: "x".into(),
                ..Settings::default()
            }
        );
    }

    #[test]
    fn modo_desconocido_vuelve_a_ganador_unico() {
        let s: Settings = serde_json::from_str(r#"{"Dist":99,"Entry":7}"#).unwrap();
        assert_eq!(s.dist, DistMode::Single);
        assert_eq!(s.entry, EntryMode::Active);
    }

    #[test]
    fn migra_repartir_con_repeticion_a_caotico() {
        let mut s: Settings = serde_json::from_str(r#"{"Dist":1,"Repeat":true}"#).unwrap();
        s.normalize();
        assert_eq!(s.dist, DistMode::Chaotic);
        assert!(!s.repeat);
    }

    #[test]
    fn normalize_corrige_rangos_y_palabra_vacia() {
        let mut s = Settings {
            prizes: 0,
            luck: 99,
            keyword: "   ".into(),
            ..Settings::default()
        };
        s.normalize();
        assert_eq!((s.prizes, s.luck), (1, MAX_LUCK));
        assert_eq!(s.keyword, DEFAULT_KEYWORD);
        let mut s = Settings {
            prizes: 500,
            keyword: "  !gane ".into(),
            ..Settings::default()
        };
        s.normalize();
        assert_eq!(s.prizes, MAX_PRIZES);
        assert_eq!(s.keyword, "!gane");
    }

    #[test]
    fn se_guarda_con_nombres_y_numeros_compatibles() {
        let s = Settings {
            dist: DistMode::Biased,
            entry: EntryMode::Keyword,
            repeat: true,
            ..Settings::default()
        };
        let v: serde_json::Value = serde_json::to_value(&s).unwrap();
        assert_eq!(v["Dist"], 4);
        assert_eq!(v["Entry"], 1);
        assert!(v.get("Repeat").is_none());
        assert_eq!(v["Keyword"], DEFAULT_KEYWORD);
        let back: Settings = serde_json::from_value(v).unwrap();
        assert_eq!(back.dist, DistMode::Biased);
    }
}
