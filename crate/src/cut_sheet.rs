use serde_json::{Value, json};

use crate::common::{PlanError, field, round};
use crate::packer::PackResult;
use crate::presets::PrinterVolume;

pub const FIELD: &str = "add_drawing";
pub const NAME: &str = "Plate Layout";

const TITLE_CAP: f64 = 5.0;
const CAP: f64 = 3.0;
const A4_HEIGHT: f64 = 297.0;
const LINES: usize = 44;
const MAX_SHEETS: usize = 25;

const COLUMNS: [(&str, f64, &str); 5] = [
    ("Plate", 26.0, "right"),
    ("Part", 34.0, "left"),
    ("Footprint (mm)", 132.0, "right"),
    ("Height (mm)", 162.0, "right"),
    ("Rot", 180.0, "right"),
];

type Line = [String; COLUMNS.len()];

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

fn fmt(v: f64) -> String {
    let r = round(v);
    if (r - r.round()).abs() < 1e-6 {
        format!("{}", r.round() as i64)
    } else {
        format!("{r:.1}")
    }
}

pub fn steps(
    vol: &PrinterVolume,
    pack: &PackResult,
    design: &str,
    name: &str,
) -> Result<Vec<(&'static str, Value)>, PlanError> {
    let mut lines: Vec<Line> = Vec::new();
    for p in &pack.placements {
        let short_name: String = p.body.chars().take(34).collect();
        lines.push([
            p.plate.to_string(),
            short_name,
            format!("{} x {}", fmt(p.placed_w), fmt(p.placed_d)),
            fmt(p.height_z),
            if p.rotated_90 { "90".into() } else { "0".into() },
        ]);
    }
    lines.push(Line::default());
    lines.push([
        pack.plates.to_string(),
        format!("Total ({} parts)", pack.placements.len()),
        format!("{} x {} mm bed", fmt(vol.width), fmt(vol.depth)),
        format!("{}%", fmt(pack.utilization_pct)),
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
                        "size": {"standard": "a4"},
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
        out.push(note(17.0, A4_HEIGHT - 20.0, TITLE_CAP, "left", title.clone()));
        out.push(note(
            17.0,
            A4_HEIGHT - 28.0,
            CAP,
            "left",
            format!(
                "{} ({} x {} x {} mm) | Plates: {} | Parts: {} | Sheet {} of {sheets}.",
                vol.label,
                fmt(vol.width),
                fmt(vol.depth),
                fmt(vol.height),
                pack.plates,
                pack.placements.len(),
                i + 1,
            ),
        ));
        for (c, (head, x, align)) in COLUMNS.iter().enumerate() {
            let cells = page
                .iter()
                .map(|l| if l[c].is_empty() { "\u{a0}" } else { l[c].as_str() });
            let text: Vec<&str> = std::iter::once(*head).chain(cells).collect();
            let middle = page.len() as f64 * CAP * 5.0 / 6.0;
            out.push(note(
                *x,
                A4_HEIGHT - 37.0 - middle,
                CAP,
                align,
                text.join("\n"),
            ));
        }
    }
    Ok(out)
}
