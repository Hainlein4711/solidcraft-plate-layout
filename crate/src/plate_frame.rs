use serde_json::{Value, json};

use crate::common::{BodyBox, PlanError, number, round};
use crate::presets::{PrinterVolume, resolve_volume};

#[derive(Debug, Clone, PartialEq)]
pub struct Request {
    pub volume: PrinterVolume,
    pub plate_index: usize,
    pub plate_gap: f64,
    pub thickness: f64,
}

pub fn request(params: &Value) -> Result<Request, PlanError> {
    let volume = resolve_volume(params)?;
    let plate_index = number(params, "plate_number", 1.0, (1.0, 20.0))? as usize;
    let plate_gap = number(params, "plate_gap", 40.0, (5.0, 200.0))?;
    let thickness = number(params, "thickness", 1.5, (0.5, 10.0))?;
    Ok(Request {
        volume,
        plate_index,
        plate_gap,
        thickness,
    })
}

pub fn box_params(r: &Request, existing: &[BodyBox]) -> Value {
    let base = format!("Build Plate {}", r.plate_index);
    let mut name = base.clone();
    let mut n = 2;
    while existing.iter().any(|b| b.name == name) {
        name = format!("{base} ({n})");
        n += 1;
    }
    let x0 = (r.plate_index - 1) as f64 * (r.volume.width + r.plate_gap);
    json!({
        "length": round(r.volume.width),
        "width": round(r.volume.depth),
        "height": round(r.thickness),
        "corner": [round(x0), 0.0, round(-r.thickness)],
        "body_name": name,
    })
}

pub fn reply(r: &Request, body: &str) -> Value {
    json!({
        "body": body,
        "printer": r.volume.label,
        "bed_mm": [r.volume.width, r.volume.depth, r.volume.height],
        "plate_number": r.plate_index,
    })
}
