use serde_json::{Value, json};

use crate::common::{BodyBox, PlanError, boolean, choice, field, number, round};
use crate::packer::{PackResult, is_plate_marker, pack};
use crate::presets::{PrinterVolume, resolve_volume};

#[derive(Debug, Clone, PartialEq)]
pub struct Request {
    pub volume: PrinterVolume,
    pub edge_margin: f64,
    pub part_gap: f64,
    pub plate_gap: f64,
    pub allow_rotate_90: bool,
    pub drop_to_z0: bool,
    pub show_plates: bool,
    pub add_drawing: bool,
    pub units: String,
    pub selected_bodies: Vec<String>,
}

pub fn request(params: &Value) -> Result<Request, PlanError> {
    let volume = resolve_volume(params)?;
    let edge_margin = number(params, "edge_margin", 5.0, (0.0, 50.0))?;
    if 2.0 * edge_margin >= volume.width.min(volume.depth) {
        return Err(field(
            "edge_margin",
            "edge margin leaves no printable area on the plate",
        ));
    }
    let part_gap = number(params, "part_gap", 8.0, (0.0, 100.0))?;
    let plate_gap = number(params, "plate_gap", 40.0, (5.0, 200.0))?;
    let allow_rotate_90 = boolean(params, "allow_rotate_90", true)?;
    let drop_to_z0 = boolean(params, "drop_to_z0", true)?;
    let show_plates = boolean(params, "show_plates", true)?;
    let add_drawing = boolean(params, "add_drawing", false)?;
    let units = choice(params, "units", "mm", &["mm", "in"])?;

    let selected_bodies = match params.get("bodies") {
        None | Some(Value::Null) => Vec::new(),
        Some(Value::Array(arr)) => arr
            .iter()
            .filter_map(|v| {
                v.as_str()
                    .map(str::to_string)
                    .or_else(|| v.get("body").and_then(Value::as_str).map(str::to_string))
                    .or_else(|| v.get("name").and_then(Value::as_str).map(str::to_string))
            })
            .collect(),
        Some(_) => return Err(field("bodies", "must be a list of body names")),
    };

    Ok(Request {
        volume,
        edge_margin,
        part_gap,
        plate_gap,
        allow_rotate_90,
        drop_to_z0,
        show_plates,
        add_drawing,
        units,
        selected_bodies,
    })
}

pub fn filter_bodies(all: &[BodyBox], selected: &[String]) -> Result<Vec<BodyBox>, PlanError> {
    let candidates: Vec<BodyBox> = if selected.is_empty() {
        all.iter()
            .filter(|b| !is_plate_marker(&b.name))
            .cloned()
            .collect()
    } else {
        all.iter()
            .filter(|b| selected.contains(&b.name) && !is_plate_marker(&b.name))
            .cloned()
            .collect()
    };
    if candidates.is_empty() {
        return Err(field(
            "bodies",
            "no printable bodies found in the design to arrange",
        ));
    }
    Ok(candidates)
}

pub fn plan_pack(r: &Request, bodies: &[BodyBox]) -> PackResult {
    pack(
        bodies,
        &r.volume,
        r.edge_margin,
        r.part_gap,
        r.plate_gap,
        r.allow_rotate_90,
        r.drop_to_z0,
    )
}

pub fn move_params(p: &crate::packer::Placement, body: &BodyBox) -> Value {
    let mut call = json!({
        "bodies": [p.body],
        "translate": [p.dx, p.dy, p.dz],
    });
    if p.rotated_90 {
        let c = body.center();
        call["origin"] = json!([round(c[0]), round(c[1]), round(c[2])]);
        call["axis"] = json!([0.0, 0.0, 1.0]);
        call["angle"] = json!(90.0);
    }
    call
}

pub fn plate_slab_params(r: &Request, plate_num: usize, existing: &[BodyBox]) -> Option<Value> {
    let name = format!("Build Plate {plate_num}");
    if existing.iter().any(|b| b.name == name) {
        return None;
    }
    let x0 = (plate_num - 1) as f64 * (r.volume.width + r.plate_gap);
    Some(json!({
        "length": round(r.volume.width),
        "width": round(r.volume.depth),
        "height": 1.0,
        "corner": [round(x0), 0.0, -1.0],
        "body_name": name,
    }))
}

pub fn reply(r: &Request, pack: &PackResult, drawing: Option<&str>) -> Value {
    let mut out = json!({
        "printer": r.volume.label,
        "bed_mm": [r.volume.width, r.volume.depth, r.volume.height],
        "units": r.units,
        "plates": pack.plates,
        "parts_arranged": pack.placements.len(),
        "utilization_pct": pack.utilization_pct,
        "oversized_bodies": pack.oversized,
        "placements": pack.placements.iter().map(|p| json!({
            "body": p.body,
            "plate": p.plate,
            "rotated_90": p.rotated_90,
            "min_xy": [p.target_min_x, p.target_min_y],
            "footprint_mm": [p.placed_w, p.placed_d],
            "height_mm": p.height_z,
            "exceeds_height": p.exceeds_height,
        })).collect::<Vec<_>>(),
    });
    if let Some(d) = drawing {
        out["drawing"] = json!(d);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn move_params_includes_rotation_when_needed() {
        let b = BodyBox {
            name: "Bracket".into(),
            min: [10.0, 20.0, 5.0],
            max: [30.0, 80.0, 25.0],
        };
        let vol = resolve_volume(&json!({"printer": "bambu-h2d-dual"})).unwrap();
        let req = request(&json!({"printer": "bambu-h2d-dual"})).unwrap();
        let res = plan_pack(&req, std::slice::from_ref(&b));
        assert_eq!(res.plates, 1);
        assert_eq!(vol.width, 300.0);
        let mv = move_params(&res.placements[0], &b);
        assert_eq!(mv["angle"], json!(90.0));
        assert_eq!(mv["bodies"], json!(["Bracket"]));
    }
}
