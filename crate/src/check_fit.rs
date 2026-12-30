use serde_json::{Value, json};

use crate::arrange::{filter_bodies, plan_pack, request};
use crate::common::{BodyBox, PlanError, round};

pub fn evaluate(params: &Value, all_bodies: &[BodyBox]) -> Result<Value, PlanError> {
    let r = request(params)?;
    let bodies = filter_bodies(all_bodies, &r.selected_bodies)?;
    let res = plan_pack(&r, &bodies);
    let too_tall: Vec<String> = res
        .placements
        .iter()
        .filter(|p| p.exceeds_height)
        .map(|p| p.body.clone())
        .collect();
    let fits_single_plate = res.plates == 1 && res.oversized.is_empty() && too_tall.is_empty();
    Ok(json!({
        "printer": r.volume.label,
        "bed_mm": [r.volume.width, r.volume.depth, r.volume.height],
        "fits_single_plate": fits_single_plate,
        "plates_needed": res.plates,
        "utilization_pct": res.utilization_pct,
        "oversized_xy": res.oversized,
        "exceeds_z": too_tall,
        "parts": bodies.iter().map(|b| json!({
            "body": b.name,
            "size_mm": [round(b.size_x()), round(b.size_y()), round(b.size_z())],
        })).collect::<Vec<_>>(),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn check_fit_reports_oversized_and_multi_plate() {
        let bodies = vec![
            BodyBox {
                name: "Small".into(),
                min: [0.0, 0.0, 0.0],
                max: [100.0, 100.0, 20.0],
            },
            BodyBox {
                name: "Tall".into(),
                min: [0.0, 0.0, 0.0],
                max: [50.0, 50.0, 250.0],
            },
        ];
        let v = evaluate(&json!({"printer": "bambu-mini"}), &bodies).unwrap();
        assert_eq!(v["fits_single_plate"], json!(false));
        assert_eq!(v["exceeds_z"], json!(["Tall"]));
    }
}
