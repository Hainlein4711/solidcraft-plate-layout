use crate::common::{BodyBox, round};
use crate::presets::PrinterVolume;

#[derive(Debug, Clone, PartialEq)]
pub struct Placement {
    pub body: String,
    pub plate: usize,
    pub rotated_90: bool,
    pub target_min_x: f64,
    pub target_min_y: f64,
    pub dx: f64,
    pub dy: f64,
    pub dz: f64,
    pub placed_w: f64,
    pub placed_d: f64,
    pub height_z: f64,
    pub exceeds_height: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PackResult {
    pub plates: usize,
    pub placements: Vec<Placement>,
    pub oversized: Vec<String>,
    pub utilization_pct: f64,
}

pub fn is_plate_marker(name: &str) -> bool {
    name.starts_with("Build Plate ")
}

/// 2D shelf bin-packing across 1..N plates arranged along +X with `plate_gap`.
pub fn pack(
    bodies: &[BodyBox],
    vol: &PrinterVolume,
    edge_margin: f64,
    part_gap: f64,
    plate_gap: f64,
    allow_rotate_90: bool,
    drop_to_z0: bool,
) -> PackResult {
    let usable_w = (vol.width - 2.0 * edge_margin).max(1.0);
    let usable_d = (vol.depth - 2.0 * edge_margin).max(1.0);

    let mut items: Vec<&BodyBox> = bodies
        .iter()
        .filter(|b| !is_plate_marker(&b.name))
        .collect();
    // Largest footprint / tallest first for tight shelf packing.
    items.sort_by(|a, b| {
        let area_a = a.size_x() * a.size_y();
        let area_b = b.size_x() * b.size_y();
        area_b
            .total_cmp(&area_a)
            .then_with(|| a.name.cmp(&b.name))
    });

    struct Shelf {
        y: f64,
        height: f64,
        cursor_x: f64,
    }
    struct PlateState {
        shelves: Vec<Shelf>,
        used_y: f64,
    }

    let mut plates: Vec<PlateState> = Vec::new();
    let mut placements = Vec::new();
    let mut oversized = Vec::new();

    for b in items {
        let (sx, sy, sz) = (b.size_x(), b.size_y(), b.size_z());
        let fits_unrot = sx <= usable_w + 1e-6 && sy <= usable_d + 1e-6;
        let fits_rot = allow_rotate_90 && sy <= usable_w + 1e-6 && sx <= usable_d + 1e-6;

        if !fits_unrot && !fits_rot {
            oversized.push(b.name.clone());
        }

        // Choose orientation that fits and minimizes shelf height (or keeps unrotated if both fit).
        let rotate = if fits_unrot && fits_rot {
            sx < sy // make wider side X, shorter side Y for lower shelf height
        } else {
            !fits_unrot && fits_rot
        };
        let (pw, pd) = if rotate { (sy, sx) } else { (sx, sy) };

        // Find first plate/shelf that fits (pw, pd), or open a new shelf/plate.
        let mut chosen: Option<(usize, f64, f64)> = None;
        'outer: for (pi, plate) in plates.iter_mut().enumerate() {
            for shelf in &mut plate.shelves {
                let x_need = if shelf.cursor_x == 0.0 {
                    pw
                } else {
                    shelf.cursor_x + part_gap + pw
                };
                if x_need <= usable_w + 1e-6 && pd <= shelf.height + 1e-6 {
                    let local_x = if shelf.cursor_x == 0.0 {
                        0.0
                    } else {
                        shelf.cursor_x + part_gap
                    };
                    shelf.cursor_x = local_x + pw;
                    chosen = Some((pi, local_x, shelf.y));
                    break 'outer;
                }
            }
            let y_need = if plate.shelves.is_empty() {
                pd
            } else {
                plate.used_y + part_gap + pd
            };
            if y_need <= usable_d + 1e-6 && pw <= usable_w + 1e-6 {
                let local_y = if plate.shelves.is_empty() {
                    0.0
                } else {
                    plate.used_y + part_gap
                };
                plate.shelves.push(Shelf {
                    y: local_y,
                    height: pd,
                    cursor_x: pw,
                });
                plate.used_y = local_y + pd;
                chosen = Some((pi, 0.0, local_y));
                break 'outer;
            }
        }

        let (plate_idx, local_x, local_y) = match chosen {
            Some(c) => c,
            None => {
                let pi = plates.len();
                plates.push(PlateState {
                    shelves: vec![Shelf {
                        y: 0.0,
                        height: pd,
                        cursor_x: pw,
                    }],
                    used_y: pd,
                });
                (pi, 0.0, 0.0)
            }
        };

        let plate_origin_x = plate_idx as f64 * (vol.width + plate_gap);
        let target_min_x = plate_origin_x + edge_margin + local_x;
        let target_min_y = edge_margin + local_y;

        // After rotating 90 deg CCW around the body's bbox center (cx, cy),
        // the rotated min corner is at (cx - sy/2, cy - sx/2).
        let c = b.center();
        let post_rot_min_x = if rotate { c[0] - sy * 0.5 } else { b.min[0] };
        let post_rot_min_y = if rotate { c[1] - sx * 0.5 } else { b.min[1] };

        let dx = round(target_min_x - post_rot_min_x);
        let dy = round(target_min_y - post_rot_min_y);
        let dz = if drop_to_z0 { round(-b.min[2]) } else { 0.0 };

        placements.push(Placement {
            body: b.name.clone(),
            plate: plate_idx + 1,
            rotated_90: rotate,
            target_min_x: round(target_min_x),
            target_min_y: round(target_min_y),
            dx,
            dy,
            dz,
            placed_w: round(pw),
            placed_d: round(pd),
            height_z: round(sz),
            exceeds_height: sz > vol.height + 1e-6,
        });
    }

    let plate_count = plates.len().max(1);
    let total_part_area: f64 = placements.iter().map(|p| p.placed_w * p.placed_d).sum();
    let total_plate_area = plate_count as f64 * vol.width * vol.depth;
    let utilization_pct = if total_plate_area > 0.0 {
        round((total_part_area / total_plate_area) * 100.0)
    } else {
        0.0
    };

    PackResult {
        plates: plates.len(),
        placements,
        oversized,
        utilization_pct,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn box_body(name: &str, w: f64, d: f64, h: f64) -> BodyBox {
        BodyBox {
            name: name.into(),
            min: [0.0, 0.0, 5.0],
            max: [w, d, 5.0 + h],
        }
    }

    #[test]
    fn packs_multiple_plates_and_ignores_plate_markers() {
        let vol = PrinterVolume {
            id: "bambu-mini".into(),
            label: "Bambu Lab A1 mini".into(),
            width: 180.0,
            depth: 180.0,
            height: 180.0,
        };
        let bodies = vec![
            box_body("Build Plate 1", 180.0, 180.0, 1.0),
            box_body("Part A", 120.0, 120.0, 20.0),
            box_body("Part B", 120.0, 120.0, 25.0),
            box_body("Part C", 40.0, 40.0, 10.0),
        ];
        let res = pack(&bodies, &vol, 5.0, 8.0, 40.0, true, true);
        assert_eq!(res.plates, 2);
        assert_eq!(res.placements.len(), 3);
        assert!(res.oversized.is_empty());
        assert!(res.placements.iter().all(|p| (p.dz - (-5.0)).abs() < 1e-6));
    }
}
