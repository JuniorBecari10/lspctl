use crate::{
    log::Format,
    registry::parser::template::interpreter::ast::{Expr, Filter},
};

#[derive(Debug, Clone)]
pub enum Value {
    Str(String),
    Bool(bool),
}

impl Value {
    pub fn into_str(self) -> anyhow::Result<String> {
        match self {
            Value::Str(s) => Ok(s),
            Value::Bool(b) => anyhow::bail!("Expected string, got bool {}", b.to_string().quote()),
        }
    }

    fn as_bool(&self) -> anyhow::Result<bool> {
        match self {
            Value::Str(s) => anyhow::bail!("Expected bool, got string {}", s.to_string().quote()),
            Value::Bool(b) => Ok(*b),
        }
    }
}
pub fn eval(expr: &Expr, ctx_json: &serde_json::Value) -> anyhow::Result<Value> {
    match expr {
        Expr::Str(s) => Ok(Value::Str(s.clone())),
        Expr::Path(segs) => resolve_path(segs, ctx_json).map(Value::Str),
        Expr::Call { name, args } => call_builtin(name, args, ctx_json),

        Expr::Pipeline { base, filters } => {
            let mut v = eval(base, ctx_json)?;

            for f in filters {
                v = apply_filter(f, v, ctx_json)?;
            }

            Ok(v)
        }
    }
}

fn resolve_path(segs: &[String], ctx_json: &serde_json::Value) -> anyhow::Result<String> {
    let rest: &[String] = if segs.first().map(String::as_str) == Some("source") {
        &segs[1..]
    } else {
        segs
    };

    let mut cur = ctx_json;
    for seg in rest {
        match cur.get(seg) {
            Some(v) => cur = v,
            None => return Ok(String::new()), // this silently replaces missing keys with "", which is needed for some packages
        }
    }

    // NOTE: if needed, treat Null here as "" as well
    match cur {
        serde_json::Value::String(s) => Ok(s.clone()),
        other => anyhow::bail!("Path {} is not a string: {other}", segs.join(".").quote()),
    }
}

fn call_builtin(name: &str, args: &[Expr], ctx_json: &serde_json::Value) -> anyhow::Result<Value> {
    match name {
        "is_platform" => {
            let want = eval(
                args.first().ok_or_else(|| {
                    anyhow::anyhow!("{} needs 1 argument", "is_platform()".quote())
                })?,
                ctx_json,
            )?
            .into_str()?;

            Ok(Value::Bool(current_platform_matches(&want)))
        }

        "take_if_not" => {
            let cond = eval(
                args.first().ok_or_else(|| {
                    anyhow::anyhow!("{} needs a condition argument", "take_if_not()".quote())
                })?,
                ctx_json,
            )?
            .as_bool()?;

            let value = args.get(1).ok_or_else(|| {
                anyhow::anyhow!("{} needs a value argument", "take_if_not()".quote())
            })?;

            if cond {
                Ok(Value::Str(String::new()))
            } else {
                eval(value, ctx_json)
            }
        }

        other => anyhow::bail!("Unknown function {}", other.quote()),
    }
}

fn apply_filter(f: &Filter, input: Value, ctx_json: &serde_json::Value) -> anyhow::Result<Value> {
    match f.name.as_str() {
        "strip_prefix" => {
            let prefix = eval(
                f.args.first().ok_or_else(|| {
                    anyhow::anyhow!("{} requires 1 argument", "strip_prefix".quote())
                })?,
                ctx_json,
            )?
            .into_str()?;

            let s = input.into_str()?;
            Ok(Value::Str(
                s.strip_prefix(prefix.as_str()).unwrap_or(&s).to_string(),
            ))
        }

        // filter form: ''yq.1' | take_if_not(is_platform('win'))': piped
        // value is the "value" arg, only condition is passed explicitly
        "take_if_not" => {
            let cond = eval(
                f.args.first().ok_or_else(|| {
                    anyhow::anyhow!("{} requires a condition argument", "take_if_not()".quote())
                })?,
                ctx_json,
            )?
            .as_bool()?;

            if cond {
                Ok(Value::Str(String::new()))
            } else {
                Ok(input)
            }
        }

        other => anyhow::bail!("Unknown filter {}", other.quote()),
    }
}

// currently there's only "win" in registry
fn current_platform_matches(name: &str) -> bool {
    let os = std::env::consts::OS;

    match name {
        "win" | "windows" => os == "windows",
        "mac" | "macos" => os == "macos",
        "linux" => os == "linux",
        other => other == os,
    }
}
