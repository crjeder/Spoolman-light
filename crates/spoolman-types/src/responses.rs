use crate::models::{Filament, Location, Rgba, Spool};
use serde::{Deserialize, Serialize};

/// Spool response with derived weight metrics included.
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct SpoolResponse {
    #[serde(flatten)]
    pub spool: Spool,
    /// used_weight = initial_weight - current_weight (None until initial_weight is set)
    pub used_weight: Option<f32>,
    /// remaining_filament = spool.net_weight - used_weight (= net_weight when initial_weight is unset; None if net_weight unknown)
    pub remaining_filament: Option<f32>,
    /// price_per_kg = spool.price / net_weight_kg; None when price or net_weight absent
    pub price_per_kg: Option<f32>,
    /// The associated filament (embedded for convenience).
    pub filament: Filament,
}

impl SpoolResponse {
    pub fn new(spool: Spool, filament: Filament) -> Self {
        // initial_weight of 0 means "not set yet" (e.g. imported data) — weight math is meaningless until it is.
        let has_initial_weight = spool.initial_weight != 0.0;
        let used_weight = has_initial_weight.then_some(spool.initial_weight - spool.current_weight);
        let remaining_filament = match used_weight {
            Some(uw) => spool.net_weight.map(|nw| nw - uw),
            None => spool.net_weight,
        };
        let price_per_kg = spool
            .price
            .zip(spool.net_weight)
            .filter(|(_, w)| *w > 0.0)
            .map(|(p, w)| p / (w / 1000.0));
        Self {
            spool,
            filament,
            used_weight,
            remaining_filament,
            price_per_kg,
        }
    }
}

/// Sum of known remaining filament and unweighted mean price per kg of the priced spools.
pub fn summarize<'a>(spools: impl IntoIterator<Item = &'a SpoolResponse>) -> (f32, Option<f32>) {
    let (mut remaining, mut price_sum, mut priced) = (0.0, 0.0, 0u32);
    for s in spools {
        remaining += s.remaining_filament.unwrap_or(0.0);
        if let Some(p) = s.price_per_kg {
            price_sum += p;
            priced += 1;
        }
    }
    (remaining, (priced > 0).then(|| price_sum / priced as f32))
}

/// Filament response (currently identical to Filament, reserved for future extension).
pub type FilamentResponse = Filament;

/// Location response with spool count.
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct LocationResponse {
    #[serde(flatten)]
    pub location: Location,
    pub spool_count: usize,
}

/// Paginated list wrapper. Total count is returned in the X-Total-Count header by handlers.
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct ListResponse<T> {
    pub items: Vec<T>,
    pub total: usize,
}

/// A filament entry returned from the SpoolmanDB proxy search.
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct SpoolmanDbEntry {
    pub manufacturer: Option<String>,
    pub material: Option<String>,
    pub material_modifier: Option<String>,
    pub diameter: Option<f32>,
    pub net_weight: Option<f32>,
    pub density: Option<f32>,
    pub print_temp: Option<i32>,
    pub bed_temp: Option<i32>,
    pub color_hex: Option<String>,
    pub color_name: Option<String>,
    pub colors: Option<Vec<Rgba>>,
}

/// Server info response for GET /info and GET /api/v1/info.
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct InfoResponse {
    pub version: String,
    pub debug: bool,
    pub data_directory: String,
    pub automatic_backup: bool,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn spool(remaining_filament: Option<f32>, price_per_kg: Option<f32>) -> SpoolResponse {
        let spool: Spool = serde_json::from_value(serde_json::json!({
            "id": 1, "filament_id": 1, "location_id": null, "colors": [], "color_name": null,
            "initial_weight": 0.0, "current_weight": 0.0, "net_weight": null,
            "registered": "2026-01-01T00:00:00Z", "first_used": null, "last_used": null,
            "comment": null, "archived": false
        }))
        .unwrap();
        let filament: Filament = serde_json::from_value(serde_json::json!({
            "id": 1, "manufacturer": null, "material": null, "material_modifier": null,
            "diameter": 1.75, "density": 1.24, "min_print_temp": null, "max_print_temp": null,
            "min_bed_temp": null, "max_bed_temp": null,
            "registered": "2026-01-01T00:00:00Z", "comment": null
        }))
        .unwrap();
        SpoolResponse { remaining_filament, price_per_kg, ..SpoolResponse::new(spool, filament) }
    }

    #[test]
    fn summarize_skips_unknown_values() {
        let spools = [
            spool(Some(500.0), Some(20.0)),
            spool(Some(300.0), Some(30.0)),
            spool(None, None),
        ];
        assert_eq!(summarize(&spools), (800.0, Some(25.0)));
        assert_eq!(summarize(&[]), (0.0, None));
    }
}
