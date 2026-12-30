use crate::packer::PackResult;
use crate::presets::PrinterVolume;

pub const PANEL: &str = "plate-layout";

#[derive(Debug, Clone, PartialEq)]
pub enum Cell {
    Text(String),
    Number(f64),
}

pub fn build_data(vol: &PrinterVolume, pack: &PackResult) -> Vec<(String, Cell)> {
    let mut out = Vec::new();
    for (i, p) in pack.placements.iter().enumerate() {
        let prefix = format!("/parts/{i}");
        let fit = if pack.oversized.contains(&p.body) {
            "Oversized XY"
        } else if p.exceeds_height {
            "Too tall (Z)"
        } else {
            "OK"
        };
        out.push((format!("{prefix}/id"), Cell::Text(format!("p:{i}:{}", p.body))));
        out.push((format!("{prefix}/plate"), Cell::Text(format!("Plate {}", p.plate))));
        out.push((format!("{prefix}/body"), Cell::Text(p.body.clone())));
        out.push((format!("{prefix}/width"), Cell::Number(p.placed_w)));
        out.push((format!("{prefix}/depth"), Cell::Number(p.placed_d)));
        out.push((format!("{prefix}/height"), Cell::Number(p.height_z)));
        out.push((format!("{prefix}/fit"), Cell::Text(fit.into())));
    }
    for (j, name) in pack.oversized.iter().enumerate() {
        let idx = pack.placements.len() + j;
        let prefix = format!("/parts/{idx}");
        out.push((format!("{prefix}/id"), Cell::Text(format!("o:{idx}:{name}"))));
        out.push((format!("{prefix}/plate"), Cell::Text("-".into())));
        out.push((format!("{prefix}/body"), Cell::Text(name.clone())));
        out.push((format!("{prefix}/width"), Cell::Number(0.0)));
        out.push((format!("{prefix}/depth"), Cell::Number(0.0)));
        out.push((format!("{prefix}/height"), Cell::Number(0.0)));
        out.push((format!("{prefix}/fit"), Cell::Text("Oversized XY".into())));
    }
    out.push(("/summary/state".into(), Cell::Text("Up to date".into())));
    out.push((
        "/summary/printer".into(),
        Cell::Text(format!(
            "{} ({} x {} x {} mm)",
            vol.label, vol.width as i64, vol.depth as i64, vol.height as i64
        )),
    ));
    out.push((
        "/summary/plates".into(),
        Cell::Text(format!(
            "{} plate(s), {} part(s), {:.1}% bed use",
            pack.plates,
            pack.placements.len(),
            pack.utilization_pct
        )),
    ));
    out
}

pub fn empty_data(vol: &PrinterVolume) -> Vec<(String, Cell)> {
    vec![
        ("/summary/state".into(), Cell::Text("No printable bodies".into())),
        (
            "/summary/printer".into(),
            Cell::Text(format!(
                "{} ({} x {} x {} mm)",
                vol.label, vol.width as i64, vol.depth as i64, vol.height as i64
            )),
        ),
        ("/summary/plates".into(), Cell::Text("0 plate(s), 0 part(s)".into())),
    ]
}

pub fn stale_data() -> Vec<(String, Cell)> {
    vec![(
        "/summary/state".into(),
        Cell::Text("Design changed - click Refresh".into()),
    )]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::packer::Placement;

    #[test]
    fn builds_plate_panel_rows_and_summary() {
        let vol = PrinterVolume {
            id: "bambu-256".into(),
            label: "Bambu Lab X1 / P1 / A1".into(),
            width: 256.0,
            depth: 256.0,
            height: 256.0,
        };
        let pack = PackResult {
            plates: 1,
            utilization_pct: 12.5,
            oversized: vec![],
            placements: vec![Placement {
                body: "Bracket".into(),
                plate: 1,
                rotated_90: false,
                placed_w: 40.0,
                placed_d: 20.0,
                height_z: 10.0,
                target_min_x: 5.0,
                target_min_y: 5.0,
                dx: 0.0,
                dy: 0.0,
                dz: 0.0,
                exceeds_height: false,
            }],
        };
        let data = build_data(&vol, &pack);
        assert!(data.contains(&("/parts/0/body".into(), Cell::Text("Bracket".into()))));
        assert!(data.contains(&("/parts/0/width".into(), Cell::Number(40.0))));
        assert!(data.contains(&("/summary/state".into(), Cell::Text("Up to date".into()))));
        assert_eq!(stale_data().len(), 1);
        assert_eq!(empty_data(&vol).len(), 3);
    }
}
