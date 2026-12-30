#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]

mod arrange;
mod check_fit;
mod common;
mod cut_sheet;
mod packer;
mod plate_frame;
mod presets;

#[cfg(target_arch = "wasm32")]
mod component {
    wit_bindgen::generate!({ path: "wit", world: "command-plugin" });

    use craft::plugin::commands;
    use craft::plugin::types::{FieldFailure, PluginError};
    use exports::craft::plugin::entry::Guest;
    use serde_json::{Value, json};

    use crate::common::{self, PlanError};
    use crate::{arrange, check_fit, cut_sheet, plate_frame};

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
                other => Err(invalid("entry", format!("unknown entry: {other}"))),
            };
            if result.is_ok() && entry != "check-fit" {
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
        Ok(out.to_string())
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
