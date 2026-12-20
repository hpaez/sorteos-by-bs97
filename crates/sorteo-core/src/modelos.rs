//! Datos con los que trabaja el motor: personas del chat, mensajes, resultados e historial.

use std::collections::{BTreeSet, HashSet};

use serde::{Deserialize, Serialize};

/// Milisegundos desde 1970 (UTC).
pub type Millis = i64;

/// Una persona vista en el chat, en la lista de Twitch o agregada a mano.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ChatUser {
    /// Nombre de usuario en minúsculas (único).
    pub login: String,
    /// Nombre como se muestra, con mayúsculas.
    pub display: String,
    /// Color del nombre en el chat, `#rrggbb` o vacío.
    pub color: String,
    pub last_seen: Millis,
    /// Último mensaje con las inscripciones abiertas.
    pub active_at: Millis,
    /// Primer mensaje con la palabra clave en la ronda actual.
    pub keyword_at: Millis,
    /// Última vez que apareció en la lista oficial de Twitch.
    pub viewer_at: Millis,
    pub msgs: u32,
    pub sub: bool,
    pub moderator: bool,
    pub vip: bool,
    pub owner: bool,
    pub manual: bool,
    pub banned: bool,
    /// Minutos (desde 1970) en que escribió con las inscripciones abiertas. Base del modo Sesgado.
    pub minutes: BTreeSet<i64>,
}

impl ChatUser {
    pub fn new(login: &str, display: &str) -> Self {
        Self {
            login: login.to_owned(),
            display: if display.is_empty() {
                login.to_owned()
            } else {
                display.to_owned()
            },
            ..Self::default()
        }
    }
}

/// Un mensaje del chat, ya leído del protocolo de Twitch.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ChatMessage {
    pub login: String,
    pub display: String,
    pub color: String,
    /// Insignias sin versión: `subscriber`, `moderator`, `vip`, `broadcaster`, `founder`…
    pub badges: HashSet<String>,
    pub sub_tag: bool,
    pub mod_tag: bool,
    pub text: String,
    /// Hora en que llegó a este PC. Es la que usa el motor para todo, porque se compara con
    /// el mismo reloj que marca el sorteo; mezclarla con la hora de Twitch causaba el bug 2.
    pub received_at: Millis,
    /// Hora que puso Twitch (`tmi-sent-ts`). Solo informativa; 0 si no vino.
    pub sent_at: Millis,
}

impl ChatMessage {
    pub fn has_badge(&self, badge: &str) -> bool {
        self.badges.contains(badge)
    }
}

/// Un premio entregado a una persona.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DrawResult {
    pub prize: String,
    pub login: String,
    pub display: String,
    pub color: String,
    /// Probabilidad que tenía de ganar este premio (0 a 1).
    pub chance: f64,
    /// Cuándo se mostró el resultado (0 = todavía no).
    pub at: Millis,
    /// Primer mensaje del ganador después de `at` (0 = no ha respondido).
    pub responded_at: Millis,
    /// Últimos mensajes del ganador (máximo 5).
    pub chat: Vec<String>,
    /// Ganadores anteriores de este premio, reemplazados por re-sorteo.
    pub excluded: Vec<String>,
}

/// Premio guardado en el historial. Mismos nombres que la versión C#.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase", default)]
pub struct HistoryItem {
    pub prize: String,
    pub display: String,
}

/// Un sorteo terminado, en `history.json`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase", default)]
pub struct HistoryEntry {
    pub at: Millis,
    pub channel: String,
    pub items: Vec<HistoryItem>,
}

/// Persona agregada a mano, en `manual.json`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase", default)]
pub struct ManualUser {
    pub login: String,
    pub display: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn display_vacio_usa_el_login() {
        assert_eq!(ChatUser::new("ana", "").display, "ana");
        assert_eq!(ChatUser::new("ana", "Ana").display, "Ana");
    }

    #[test]
    fn historial_compatible_con_la_version_csharp() {
        let json = r#"[{"At":1797656749000,"Channel":"bassote97","Items":[{"Prize":"Juego","Display":"Ana"}]}]"#;
        let h: Vec<HistoryEntry> = serde_json::from_str(json).unwrap();
        assert_eq!(h[0].channel, "bassote97");
        assert_eq!(
            h[0].items[0],
            HistoryItem {
                prize: "Juego".into(),
                display: "Ana".into()
            }
        );
        assert_eq!(serde_json::to_string(&h).unwrap(), json);
    }

    #[test]
    fn agregados_a_mano_compatibles() {
        let m: Vec<ManualUser> =
            serde_json::from_str(r#"[{"Login":"beto","Display":"Beto"}]"#).unwrap();
        assert_eq!(m[0].login, "beto");
    }
}
