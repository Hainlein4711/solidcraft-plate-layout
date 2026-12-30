use serde_json::{Value, json};

use crate::common::{PlanError, field, round};
use crate::packer::PackResult;
use crate::presets::PrinterVolume;

pub const FIELD: &str = "add_drawing";
pub const NAME: &str = "Plate Layout";

const TITLE_CAP: f64 = 5.0;
const CAP: f64 = 3.0;
const A4_HEIGHT: f64 = 297.0;
const LETTER_HEIGHT: f64 = 279.4;
const LINES: usize = 40;
const MAX_SHEETS: usize = 25;

type Column = (&'static str, f64, &'static str);

fn columns(inches: bool) -> [Column; 5] {
    if inches {
        [
            ("Plate", 26.0, "right"),
            ("Part", 34.0, "left"),
            ("Footprint (in)", 132.0, "right"),
            ("Height (in)", 162.0, "right"),
            ("Rot", 180.0, "right"),
        ]
    } else {
        [
            ("Plate", 26.0, "right"),
            ("Part", 34.0, "left"),
            ("Footprint (mm)", 132.0, "right"),
            ("Height (mm)", 162.0, "right"),
            ("Rot", 180.0, "right"),
        ]
    }
}

type Line = [String; 5];

pub fn unique_name(drawings: &Value, base: &str) -> String {
    let taken: Vec<&str> = drawings
        .get("drawings")
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .filter_map(|d| d.get("name").and_then(Value::as_str))
                .collect()
        })
        .unwrap_or_default();
    if !taken.contains(&base) {
        return base.to_string();
    }
    (2..1000)
        .map(|n| format!("{base} {n}"))
        .find(|c| !taken.contains(&c.as_str()))
        .unwrap_or_else(|| base.to_string())
}

fn fmt_mm(v: f64) -> String {
    let r = round(v);
    if (r - r.round()).abs() < 1e-6 {
        format!("{}", r.round() as i64)
    } else {
        format!("{r:.1}")
    }
}

fn fmt_dim(mm: f64, inches: bool) -> String {
    if inches {
        let v = (mm / 25.4 * 100.0).round() / 100.0;
        if (v - v.round()).abs() < 1e-6 {
            format!("{}", v.round() as i64)
        } else {
            format!("{v:.2}")
                .trim_end_matches('0')
                .trim_end_matches('.')
                .to_string()
        }
    } else {
        fmt_mm(mm)
    }
}

pub fn steps(
    vol: &PrinterVolume,
    pack: &PackResult,
    design: &str,
    name: &str,
    inches: bool,
) -> Result<Vec<(&'static str, Value)>, PlanError> {
    let mut lines: Vec<Line> = Vec::new();
    for p in &pack.placements {
        let short_name: String = p.body.chars().take(34).collect();
        lines.push([
            p.plate.to_string(),
            short_name,
            format!("{} x {}", fmt_dim(p.placed_w, inches), fmt_dim(p.placed_d, inches)),
            fmt_dim(p.height_z, inches),
            if p.rotated_90 { "90".into() } else { "0".into() },
        ]);
    }
    let unit_label = if inches { "in" } else { "mm" };
    lines.push(Line::default());
    lines.push([
        pack.plates.to_string(),
        format!("Total ({} parts)", pack.placements.len()),
        format!(
            "{} x {} {unit_label} bed",
            fmt_dim(vol.width, inches),
            fmt_dim(vol.depth, inches)
        ),
        format!("{}%", fmt_mm(pack.utilization_pct)),
        String::new(),
    ]);

    let sheets = lines.len().div_ceil(LINES).max(1);
    if sheets > MAX_SHEETS {
        return Err(field(
            FIELD,
            format!("plate layout needs {sheets} sheets, at most {MAX_SHEETS} are possible"),
        ));
    }
    let title = match design.trim() {
        "" => NAME.to_string(),
        d => format!("{NAME}: {}", d.chars().take(45).collect::<String>()),
    };

    let (paper_size, page_height) = if inches {
        (json!({"custom": {"sides_mm": [215.9, 279.4]}}), LETTER_HEIGHT)
    } else {
        (json!({"standard": "a4"}), A4_HEIGHT)
    };
    let cols = columns(inches);

    let mut out = Vec::new();
    for (i, page) in lines.chunks(LINES).enumerate() {
        let sheet = format!("{NAME} {}", i + 1);
        if i == 0 {
            out.push((
                "drawing.create",
                json!({
                    "name": name,
                    "template": "iso-a4-part",
                    "reply": "short",
                    "first_sheet_name": sheet,
                    "first_sheet_paper": {
                        "size": paper_size,
                        "orientation": "portrait"
                    },
                    "omit_first_sheet_title_block": true,
                }),
            ));
        } else {
            out.push(("drawing.sheet.add", json!({"name": sheet})));
        }

        let note = |x: f64, y: f64, cap: f64, align: &str, text: String| {
            (
                "drawing.note.add",
                json!({
                    "anchor": {"sheet": sheet},
                    "at": [x, y],
                    "content": text,
                    "cap_mm": cap,
                    "align": align,
                }),
            )
        };
        out.push(note(17.0, page_height - 20.0, TITLE_CAP, "left", title.clone()));
        out.push(note(
            17.0,
            page_height - 28.0,
            CAP,
            "left",
            format!(
                "{} ({} x {} x {} {unit_label}) | Plates: {} | Parts: {} | Sheet {} of {sheets}.",
                vol.label,
                fmt_dim(vol.width, inches),
                fmt_dim(vol.depth, inches),
                fmt_dim(vol.height, inches),
                pack.plates,
                pack.placements.len(),
                i + 1,
            ),
        ));
        for (c, (head, x, align)) in cols.iter().enumerate() {
            let cells = page
                .iter()
                .map(|l| if l[c].is_empty() { "\u{a0}" } else { l[c].as_str() });
            let text: Vec<&str> = std::iter::once(*head).chain(cells).collect();
            let middle = page.len() as f64 * CAP * 5.0 / 6.0;
            out.push(note(
                *x,
                page_height - 37.0 - middle,
                CAP,
                align,
                text.join("\n"),
            ));
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::packer::Placement;

    fn sample() -> (PrinterVolume, PackResult) {
        let vol = PrinterVolume {
            id: "bambu-256".into(),
            label: "Bambu Lab X1 / P1 / A1".into(),
            width: 254.0,
            depth: 254.0,
            height: 254.0,
        };
        let pack = PackResult {
            plates: 1,
            utilization_pct: 25.0,
            oversized: vec![],
            placements: vec![Placement {
                body: "Bracket".into(),
                plate: 1,
                rotated_90: false,
                placed_w: 50.8,
                placed_d: 25.4,
                height_z: 12.7,
                target_min_x: 5.0,
                target_min_y: 5.0,
                dx: 0.0,
                dy: 0.0,
                dz: 0.0,
                exceeds_height: false,
            }],
        };
        (vol, pack)
    }

    #[test]
    fn mm_uses_a4_and_millimetres() {
        let (vol, pack) = sample();
        let out = steps(&vol, &pack, "Demo", NAME, false).unwrap();
        assert_eq!(out[0].1["first_sheet_paper"]["size"]["standard"], "a4");
        let notes: Vec<&str> = out
            .iter()
            .filter(|(c, _)| *c == "drawing.note.add")
            .filter_map(|(_, v)| v["content"].as_str())
            .collect();
        assert!(notes[1].contains("254 x 254 x 254 mm"));
        assert!(notes[4].contains("Footprint (mm)"));
        assert!(notes[4].contains("50.8 x 25.4"));
    }

    #[test]
    fn inches_uses_letter_and_converts_values() {
        let (vol, pack) = sample();
        let out = steps(&vol, &pack, "Demo", NAME, true).unwrap();
        assert_eq!(
            out[0].1["first_sheet_paper"]["size"]["custom"]["sides_mm"],
            json!([215.9, 279.4])
        );
        let notes: Vec<&str> = out
            .iter()
            .filter(|(c, _)| *c == "drawing.note.add")
            .filter_map(|(_, v)| v["content"].as_str())
            .collect();
        assert!(notes[1].contains("10 x 10 x 10 in"));
        assert!(notes[4].contains("Footprint (in)"));
        assert!(notes[4].contains("2 x 1"));
        assert!(notes[5].contains("Height (in)"));
        assert!(notes[5].contains("0.5"));
    }
}
