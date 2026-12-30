use serde_json::Value;

#[derive(Debug, Clone, PartialEq)]
pub enum PlanError {
    Field {
        field: &'static str,
        reason: String,
    },
}

pub fn field(field: &'static str, reason: impl Into<String>) -> PlanError {
    PlanError::Field {
        field,
        reason: reason.into(),
    }
}

pub fn round(v: f64) -> f64 {
    (v * 1000.0).round() / 1000.0
}

pub fn object(params: &Value) -> Result<(), PlanError> {
    if params.is_object() {
        Ok(())
    } else {
        Err(field("params", "must be a JSON object"))
    }
}

pub fn number(
    params: &Value,
    key: &'static str,
    default: f64,
    (min, max): (f64, f64),
) -> Result<f64, PlanError> {
    match params.get(key) {
        None | Some(Value::Null) => Ok(default),
        Some(v) => {
            let n = v
                .as_f64()
                .ok_or_else(|| field(key, "must be a number"))?;
            if !n.is_finite() || n < min || n > max {
                return Err(field(key, format!("must be between {min} and {max}")));
            }
            Ok(n)
        }
    }
}

pub fn boolean(params: &Value, key: &'static str, default: bool) -> Result<bool, PlanError> {
    match params.get(key) {
        None | Some(Value::Null) => Ok(default),
        Some(v) => v.as_bool().ok_or_else(|| field(key, "must be true or false")),
    }
}

pub fn choice(
    params: &Value,
    key: &'static str,
    default: &str,
    allowed: &[&str],
) -> Result<String, PlanError> {
    match params.get(key) {
        None | Some(Value::Null) => Ok(default.to_string()),
        Some(v) => {
            let s = v
                .as_str()
                .ok_or_else(|| field(key, "must be a text value"))?;
            if allowed.contains(&s) {
                Ok(s.to_string())
            } else {
                Err(field(key, format!("must be one of: {}", allowed.join(", "))))
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct BodyBox {
    pub name: String,
    pub min: [f64; 3],
    pub max: [f64; 3],
}

impl BodyBox {
    pub fn size_x(&self) -> f64 {
        (self.max[0] - self.min[0]).max(0.0)
    }

    pub fn size_y(&self) -> f64 {
        (self.max[1] - self.min[1]).max(0.0)
    }

    pub fn size_z(&self) -> f64 {
        (self.max[2] - self.min[2]).max(0.0)
    }

    pub fn center(&self) -> [f64; 3] {
        [
            0.5 * (self.min[0] + self.max[0]),
            0.5 * (self.min[1] + self.max[1]),
            0.5 * (self.min[2] + self.max[2]),
        ]
    }
}

pub fn parse_bodies(measure: &Value) -> Vec<BodyBox> {
    let mut out = Vec::new();
    let Some(arr) = measure.get("bodies").and_then(Value::as_array) else {
        return out;
    };
    for b in arr {
        let Some(name) = b.get("name").and_then(Value::as_str) else {
            continue;
        };
        let Some(bb) = b.get("bbox") else {
            continue;
        };
        let (Some(min), Some(max)) = (vec3(bb.get("min")), vec3(bb.get("max"))) else {
            continue;
        };
        out.push(BodyBox {
            name: name.to_string(),
            min,
            max,
        });
    }
    out
}

fn vec3(v: Option<&Value>) -> Option<[f64; 3]> {
    let a = v?.as_array()?;
    let x = a.first()?.as_f64()?;
    let y = a.get(1)?.as_f64()?;
    let z = a.get(2)?.as_f64()?;
    (x.is_finite() && y.is_finite() && z.is_finite()).then_some([x, y, z])
}
