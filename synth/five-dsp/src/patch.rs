//! Patch files: JSON with each control's position by id. Unknown ids are ignored and missing
//! ones take their defaults, so patches survive the parameter list growing.

use crate::params::{P, PARAMS, Params};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const FORMAT: &str = "five-patch";
pub const VERSION: u32 = 1;

#[derive(Clone, Debug, PartialEq)]
pub struct Patch {
    pub name: String,
    pub params: Params,
}

impl Default for Patch {
    fn default() -> Self {
        Patch {
            name: "Init".into(),
            params: Params::default(),
        }
    }
}

#[derive(Serialize, Deserialize)]
struct File {
    #[serde(default)]
    format: String,
    #[serde(default)]
    version: u32,
    #[serde(default)]
    name: String,
    #[serde(default)]
    params: BTreeMap<String, f32>,
}

impl Patch {
    pub fn to_json(&self) -> String {
        let params = PARAMS
            .iter()
            .zip(self.params.values.iter())
            .map(|(p, v)| (p.id.to_string(), *v))
            .collect();
        let f = File {
            format: FORMAT.into(),
            version: VERSION,
            name: self.name.clone(),
            params,
        };
        serde_json::to_string_pretty(&f).expect("patch serialises")
    }

    pub fn from_json(s: &str) -> Result<Patch, String> {
        let f: File = serde_json::from_str(s).map_err(|e| e.to_string())?;
        if !f.format.is_empty() && f.format != FORMAT {
            return Err(format!("not a Five patch (format \"{}\")", f.format));
        }
        let mut params = Params::default();
        for (id, v) in f.params {
            if let Some(p) = P::from_id(&id) {
                params.set(p, v);
            }
        }
        Ok(Patch {
            name: if f.name.is_empty() {
                "Untitled".into()
            } else {
                f.name
            },
            params,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips_and_tolerates_unknown_ids() {
        let mut p = Patch::default();
        p.name = "Brass".into();
        p.params.set(P::FilterCutoff, 0.31);
        p.params.set(P::VoiceCount, 2.0);
        let back = Patch::from_json(&p.to_json()).unwrap();
        assert_eq!(back, p);
        let q = Patch::from_json(r#"{"params": {"filter.cutoff": 0.2, "nope": 1}}"#).unwrap();
        assert_eq!(q.params.get(P::FilterCutoff), 0.2);
        assert_eq!(q.params.get(P::MixOscA), P::MixOscA.info().default);
    }
}
