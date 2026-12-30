use serde_json::Value;

use crate::common::{PlanError, choice, number};

pub const PRINTERS: &[&str] = &[
    "bambu-256",
    "bambu-h2s",
    "bambu-h2d-single",
    "bambu-h2d-dual",
    "bambu-mini",
    "prusa-mk4",
    "prusa-xl",
    "voron-300",
    "voron-350",
    "ender-220",
    "custom",
];

#[derive(Debug, Clone, PartialEq)]
pub struct PrinterVolume {
    pub id: String,
    pub label: String,
    pub width: f64,
    pub depth: f64,
    pub height: f64,
}

pub fn resolve_volume(params: &Value) -> Result<PrinterVolume, PlanError> {
    let id = choice(params, "printer", "bambu-256", PRINTERS)?;
    let (label, w, d, h) = match id.as_str() {
        "bambu-256" => ("Bambu Lab X1 / P1 / A1", 256.0, 256.0, 256.0),
        "bambu-h2s" => ("Bambu Lab H2S", 340.0, 320.0, 340.0),
        "bambu-h2d-single" => ("Bambu Lab H2D (Single-Nozzle)", 325.0, 320.0, 325.0),
        "bambu-h2d-dual" => ("Bambu Lab H2D (Dual-Nozzle)", 300.0, 320.0, 325.0),
        "bambu-mini" => ("Bambu Lab A1 mini", 180.0, 180.0, 180.0),
        "prusa-mk4" => ("Prusa MK4 / CORE One", 250.0, 210.0, 220.0),
        "prusa-xl" => ("Prusa XL", 360.0, 360.0, 360.0),
        "voron-300" => ("Voron 2.4 / Trident 300", 300.0, 300.0, 280.0),
        "voron-350" => ("Voron 2.4 / Trident 350", 350.0, 350.0, 330.0),
        "ender-220" => ("Ender 3 / 220 mm", 220.0, 220.0, 250.0),
        "custom" => (
            "Custom",
            number(params, "plate_width", 256.0, (50.0, 1000.0))?,
            number(params, "plate_depth", 256.0, (50.0, 1000.0))?,
            number(params, "plate_height", 256.0, (50.0, 1000.0))?,
        ),
        _ => unreachable!(),
    };
    Ok(PrinterVolume {
        id,
        label: label.to_string(),
        width: w,
        depth: d,
        height: h,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn resolves_h_series_and_custom() {
        let h2s = resolve_volume(&json!({"printer": "bambu-h2s"})).unwrap();
        assert_eq!((h2s.width, h2s.depth, h2s.height), (340.0, 320.0, 340.0));

        let h2d_dual = resolve_volume(&json!({"printer": "bambu-h2d-dual"})).unwrap();
        assert_eq!(
            (h2d_dual.width, h2d_dual.depth, h2d_dual.height),
            (300.0, 320.0, 325.0)
        );

        let custom = resolve_volume(&json!({
            "printer": "custom",
            "plate_width": 420.0,
            "plate_depth": 420.0,
            "plate_height": 500.0
        }))
        .unwrap();
        assert_eq!(
            (custom.width, custom.depth, custom.height),
            (420.0, 420.0, 500.0)
        );
    }
}
