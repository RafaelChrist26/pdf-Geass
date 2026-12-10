//! Headless entry point. The caller supplies paths, never a worker location or shell command.
use super::{ocr_copy, open, page_copy, privacy, Result, Store};
use serde::Deserialize;
use serde_json::{json, Value};
use std::{
    io::Read,
    path::{Path, PathBuf},
};

#[derive(Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
struct Job {
    inputs: Vec<PathBuf>,
    output: PathBuf,
    after: u32,
    pages: Vec<u32>,
    value: String,
    lang: String,
    confirm: bool,
    masks: Vec<privacy::Mask>,
}
fn runtime() -> Result<PathBuf> {
    let ctx: tauri::Context<tauri::Wry> = tauri::generate_context!();
    tauri::utils::platform::resource_dir(ctx.package_info(), &Default::default())
        .map(|p| p.join("runtime"))
        .map_err(|_| "Runtime missing".into())
}
async fn execute(op: &str, j: Job, dir: &Path) -> Result<String> {
    if op == "ocr" && !cfg!(target_os = "linux") {
        return Err("Windows OCR unavailable".into());
    }
    if j.inputs.len() > 16
        || j.inputs.is_empty()
        || (op != "merge" && j.inputs.len() != 1)
        || (op == "merge" && j.inputs.len() < 2)
        || j.output.as_os_str().is_empty()
    {
        return Err("Invalid input/output count".into());
    }
    let path = std::path::absolute(&j.output).map_err(|_| "Invalid output")?;
    let mut inputs = j.inputs.into_iter();
    let store = Store::default();
    let doc = open(inputs.next().unwrap(), dir.into(), store.clone())?;
    let result = match op {
        "redact" if j.confirm => privacy::redact_to(store, doc.id, j.masks, path).await?,
        "redact" => return Err("Redaction requires confirm:true and reviewed masks".into()),
        "ocr" => ocr_copy::ocr_to(store, doc.id, j.lang, path).await?,
        "merge" | "split" | "compress" | "stamp" => {
            let source = {
                let mut g = store.0.lock().map_err(|_| "No session")?;
                let s = g.as_mut().ok_or("No session")?;
                use std::io::Write;
                writeln!(s.input, "permit 0").map_err(|_| "Worker unavailable")?;
                if s.line()? != "1" {
                    return Err("Unsupported document".into());
                }
                s.source.clone()
            };
            let pages = if op == "split" {
                vec![j.after]
            } else {
                j.pages
            };
            let mut edit = json!({"op":op,"pages":pages});
            if op == "stamp" {
                edit["content"] = json!({"value":j.value})
            }
            page_copy::publish_edit(
                source,
                dir.into(),
                doc.pages,
                serde_json::from_value(edit).map_err(|_| "Unsupported edit")?,
                inputs.collect(),
                path,
            )
            .await?
        }
        _ => return Err("Unsupported operation".into()),
    };
    result.ok_or("No output".into())
}
fn command(args: &[String], input: impl Read) -> (i32, Value) {
    let usage = || {
        (
            2,
            json!({"ok":false,"error":"Usage: immergreen-pdf <merge|split|compress|ocr|redact|stamp|batch> --json < request.json"}),
        )
    };
    if args == ["--help"] {
        return (
            0,
            json!({"ok":true,"usage":"immergreen-pdf <command> --json; JSON stdin/stdout, see docs/cli.md","commands":["merge","split","compress","ocr","redact","stamp","batch"],"exit":{"success":0,"failure":1,"usage":2}}),
        );
    }
    let [op, flag] = args else { return usage() };
    if flag != "--json"
        || !matches!(
            op.as_str(),
            "merge" | "split" | "compress" | "ocr" | "redact" | "stamp" | "batch"
        )
    {
        return usage();
    }
    let mut data = vec![];
    if input.take(131073).read_to_end(&mut data).is_err() || data.len() > 131072 {
        return usage();
    }
    let dir = match runtime() {
        Ok(p) => p,
        Err(e) => return (1, json!({"ok":false,"error":e})),
    };
    if op == "batch" {
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Batch {
            jobs: Vec<Job>,
        }
        let Ok(b) = serde_json::from_slice::<Batch>(&data) else {
            return usage();
        };
        if b.jobs.is_empty() || b.jobs.len() > 16 {
            return usage();
        }
        let mut out = vec![];
        let mut ok = true;
        for j in b.jobs {
            out.push(
                match tauri::async_runtime::block_on(execute("compress", j, &dir)) {
                    Ok(p) => json!({"ok":true,"output":p}),
                    Err(e) => {
                        ok = false;
                        json!({"ok":false,"error":e})
                    }
                },
            );
        }
        (if ok { 0 } else { 1 }, json!({"ok":ok,"results":out}))
    } else {
        let Ok(j) = serde_json::from_slice::<Job>(&data) else {
            return usage();
        };
        match tauri::async_runtime::block_on(execute(op, j, &dir)) {
            Ok(p) => (0, json!({"ok":true,"output":p})),
            Err(e) => (1, json!({"ok":false,"error":e})),
        }
    }
}
pub fn run() -> i32 {
    let Ok(args) = std::env::args_os()
        .skip(1)
        .map(|o| o.into_string())
        .collect::<std::result::Result<Vec<_>, _>>()
    else {
        return 2;
    };
    let (rc, v) = command(&args, std::io::stdin().lock());
    println!("{v}");
    rc
}
