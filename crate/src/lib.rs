#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]

mod arrange;
mod check_fit;
mod common;
mod cut_sheet;
mod packer;
mod panel;
mod plate_frame;
mod presets;

#[cfg(target_arch = "wasm32")]
mod component {
    wit_bindgen::generate!({ path: "wit", world: "panel-plugin" });

    use craft::plugin::commands;
    use craft::plugin::types::{Datum, FieldFailure, PluginError, Value as Cell};
    use craft::plugin::ui;
    use exports::craft::plugin::entry::Guest;
    use exports::craft::plugin::ui_provider;
    use serde_json::{Value, json};

    use crate::common::{self, PlanError};
    use crate::{arrange, check_fit, cut_sheet, panel, plate_frame, presets};

    struct Plugin;

    impl Guest for Plugin {
        fn execute(entry: String, params: String) -> Result<String, PluginError> {
            let params: Value =
                serde_json::from_str(&params).map_err(|e| invalid("params", e.to_string()))?;
            common::object(&params).map_err(from_plan)?;
            let result = match entry.as_str() {
                "arrange-plates" => run_arrange(&params),
                "add-plate-frame" => run_plate_frame(&params),
                "check-fit" => run_check_fit(&params),
                "plate-panel" => run_plate_panel(&params),
                "plate-changed" => {
                    ui::set_data(panel::PANEL, &to_data(panel::stale_data()))?;
                    Ok("{}".into())
                }
                other => Err(invalid("entry", format!("unknown entry: {other}"))),
            };
            if result.is_ok() && !matches!(entry.as_str(), "check-fit" | "plate-panel" | "plate-changed") {
                let _ = commands::run("view.fit", "{}");
            }
            result
        }
    }

    fn run(command: &str, params: &Value) -> Result<Value, PluginError> {
        parse(&commands::run(command, &params.to_string())?)
    }

    fn run_arrange(params: &Value) -> Result<String, PluginError> {
        let r = arrange::request(params).map_err(from_plan)?;
        let measure = run("inspect.measure", &json!({"summary": true}))?;
        let all_bodies = common::parse_bodies(&measure);
        let bodies = arrange::filter_bodies(&all_bodies, &r.selected_bodies).map_err(from_plan)?;
        let pack = arrange::plan_pack(&r, &bodies);

        for p in &pack.placements {
            let Some(body) = bodies.iter().find(|b| b.name == p.body) else {
                continue;
            };
            let mv = arrange::move_params(p, body);
            run("solid.move", &mv)?;
        }

        if r.show_plates {
            for plate_num in 1..=pack.plates {
                if let Some(slab) = arrange::plate_slab_params(&r, plate_num, &all_bodies) {
                    run("solid.box", &slab)?;
                }
            }
        }

        let drawing = if r.add_drawing {
            let design = run(
                "document.inspect",
                &json!({"timeline": "summary", "bodies": false, "sketches": false}),
            )?;
            let drawings = run("drawing.list", &json!({}))?;
            let name = cut_sheet::unique_name(&drawings, cut_sheet::NAME);
            let title = design.get("name").and_then(Value::as_str).unwrap_or_default();
            for (cmd, call) in
                cut_sheet::steps(&r.volume, &pack, title, &name, r.units == "in")
                    .map_err(from_plan)?
            {
                commands::run(cmd, &call.to_string())?;
            }
            commands::run("drawing.close", "{}")?;
            Some(name)
        } else {
            None
        };

        let _ = ui::clear_data(panel::PANEL);
        let _ = ui::set_data(panel::PANEL, &to_data(panel::build_data(&r.volume, &pack)));
        Ok(arrange::reply(&r, &pack, drawing.as_deref()).to_string())
    }

    fn run_plate_frame(params: &Value) -> Result<String, PluginError> {
        let r = plate_frame::request(params).map_err(from_plan)?;
        let measure = run("inspect.measure", &json!({"summary": true}))?;
        let existing = common::parse_bodies(&measure);
        let call = plate_frame::box_params(&r, &existing);
        let reply = commands::run("solid.box", &call.to_string())?;
        let body = created(&reply, "Build Plate 1");
        Ok(plate_frame::reply(&r, &body).to_string())
    }

    fn run_check_fit(params: &Value) -> Result<String, PluginError> {
        let measure = run("inspect.measure", &json!({"summary": true}))?;
        let all_bodies = common::parse_bodies(&measure);
        let out = check_fit::evaluate(params, &all_bodies).map_err(from_plan)?;
        let vol = presets::resolve_volume(params).unwrap_or_else(|_| presets::PrinterVolume {
            id: "bambu-256".into(),
            label: "Bambu Lab X1 / P1 / A1".into(),
            width: 256.0,
            depth: 256.0,
            height: 256.0,
        });
        let bodies: Vec<_> = all_bodies
            .into_iter()
            .filter(|b| !crate::packer::is_plate_marker(&b.name))
            .collect();
        let pack = crate::packer::pack(&bodies, &vol, 5.0, 8.0, 40.0, true, true);
        let _ = ui::clear_data(panel::PANEL);
        let _ = ui::set_data(panel::PANEL, &to_data(panel::build_data(&vol, &pack)));
        Ok(out.to_string())
    }

    fn run_plate_panel(params: &Value) -> Result<String, PluginError> {
        let vol = presets::resolve_volume(params).map_err(from_plan)?;
        let measure = run("inspect.measure", &json!({"summary": true}))?;
        let bodies: Vec<_> = common::parse_bodies(&measure)
            .into_iter()
            .filter(|b| !crate::packer::is_plate_marker(&b.name))
            .collect();
        ui::clear_data(panel::PANEL)?;
        let reply = if bodies.is_empty() {
            ui::set_data(panel::PANEL, &to_data(panel::empty_data(&vol)))?;
            json!({"printer": vol.label, "plates": 0, "parts": 0})
        } else {
            let pack = crate::packer::pack(&bodies, &vol, 5.0, 8.0, 40.0, true, true);
            ui::set_data(panel::PANEL, &to_data(panel::build_data(&vol, &pack)))?;
            json!({
                "printer": vol.label,
                "plates": pack.plates,
                "parts": pack.placements.len(),
                "utilization_pct": pack.utilization_pct,
                "oversized": pack.oversized,
            })
        };
        ui::show_panel(panel::PANEL, true)?;
        Ok(reply.to_string())
    }

    fn to_data(cells: Vec<(String, panel::Cell)>) -> Vec<Datum> {
        cells
            .into_iter()
            .map(|(path, cell)| Datum {
                path,
                value: match cell {
                    panel::Cell::Text(t) => Cell::Text(t),
                    panel::Cell::Number(n) => Cell::Number(n),
                },
            })
            .collect()
    }

    impl ui_provider::Guest for Plugin {
        fn describe() -> ui::Declarations {
            declarations()
        }
        fn on_event(_event: ui::UiEvent) -> Result<(), PluginError> {
            Ok(())
        }
        fn on_enter(_workspace: String) -> Result<(), PluginError> {
            Ok(())
        }
        fn on_exit(_workspace: String) -> Result<(), PluginError> {
            Ok(())
        }
    }

    fn declarations() -> ui::Declarations {
        use ui::{
            ButtonSpec, Column, Declarations, DockZone, Field, FieldKind, FormSpec, Layout, Node,
            PanelSpec, SelectionMode, TableSpec, Widget,
        };
        let col = |key: &str, label: &str, unit: Option<&str>| Column {
            key: key.into(),
            label: label.into(),
            unit: unit.map(str::to_string),
        };
        let field = |key: &str, label: &str| Field {
            key: key.into(),
            label: label.into(),
            kind: FieldKind::Text,
            choices: Vec::new(),
            on_change: None,
        };
        Declarations {
            ui_version: 1,
            panels: vec![PanelSpec {
                id: panel::PANEL.into(),
                title: "Plate Layout".into(),
                zones: vec![DockZone::Bottom, DockZone::Right],
                layout: Layout {
                    root: 0,
                    nodes: vec![
                        Node {
                            widget: Widget::Group(vec![1, 2, 3]),
                        },
                        Node {
                            widget: Widget::Toolbar(vec![
                                ButtonSpec {
                                    label: "Refresh".into(),
                                    icon: None,
                                    entry: "plate-panel".into(),
                                },
                                ButtonSpec {
                                    label: "Arrange Plates".into(),
                                    icon: None,
                                    entry: "arrange-plates".into(),
                                },
                                ButtonSpec {
                                    label: "Check Fit".into(),
                                    icon: None,
                                    entry: "check-fit".into(),
                                },
                            ]),
                        },
                        Node {
                            widget: Widget::Table(TableSpec {
                                bind: "/parts".into(),
                                row_id: "id".into(),
                                columns: vec![
                                    col("plate", "Plate", None),
                                    col("body", "Part", None),
                                    col("width", "Width", Some("length")),
                                    col("depth", "Depth", Some("length")),
                                    col("height", "Height", Some("length")),
                                    col("fit", "Fit", None),
                                ],
                                select: SelectionMode::None,
                                on_select: None,
                                on_edit: None,
                            }),
                        },
                        Node {
                            widget: Widget::Form(FormSpec {
                                bind: "/summary".into(),
                                fields: vec![
                                    field("state", "Status"),
                                    field("printer", "Printer"),
                                    field("plates", "Summary"),
                                ],
                            }),
                        },
                    ],
                },
            }],
            workspaces: Vec::new(),
        }
    }

    fn parse(reply: &str) -> Result<Value, PluginError> {
        serde_json::from_str(reply).map_err(|e| invalid("reply", e.to_string()))
    }

    fn created(reply: &str, default: &str) -> String {
        parse(reply)
            .ok()
            .and_then(|v| {
                v.get("created_bodies")
                    .and_then(Value::as_array)
                    .and_then(|a| a.first())
                    .and_then(Value::as_str)
                    .or_else(|| v.get("body").and_then(Value::as_str))
                    .map(str::to_owned)
            })
            .unwrap_or_else(|| default.to_owned())
    }

    fn from_plan(err: PlanError) -> PluginError {
        match err {
            PlanError::Field { field, reason } => invalid(field, reason),
        }
    }

    fn invalid(field: &'static str, reason: impl Into<String>) -> PluginError {
        PluginError::InvalidInput(FieldFailure {
            field: field.into(),
            reason: reason.into(),
        })
    }

    export!(Plugin);
}
