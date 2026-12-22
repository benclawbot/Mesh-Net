use mesh_core::{Scenario, decide};
use mesh_sim::{Policy, Trace, replay};
use std::io::Read;
use std::{env, fs, process};
fn input<T: serde::de::DeserializeOwned>(path: &str) -> Result<T, String> {
    let mut b = Vec::new();
    fs::File::open(path)
        .map_err(|e| e.to_string())?
        .take(65537)
        .read_to_end(&mut b)
        .map_err(|e| e.to_string())?;
    if b.len() > 65536 {
        return Err("CONTROL_RECORD_TOO_LARGE".into());
    }
    serde_json::from_slice(&b).map_err(|e| e.to_string())
}
fn show(x: &impl serde::Serialize) -> Result<(), String> {
    println!(
        "{}",
        serde_json::to_string_pretty(x).map_err(|e| e.to_string())?
    );
    Ok(())
}
fn run(args: &[String]) -> Result<(), String> {
    let a: Vec<&str> = args.iter().map(String::as_str).collect();
    match a.as_slice() {
        [] | ["help"] | ["--help"] => {
            println!(
                "Mesh-Net | synthetic feasibility lab; no network service\n  plan [owner|lab3|lab5|tiny|boundary|cold|small-graph|full|mandatory]\n  plan --file SCENARIO.json\n  replay TRACE.json\n  init STATE_DIR  (new, private directory)\n  fixture STATE_DIR JOB_ID --allow-synthetic-fixture\n  status|cancel|get STATE_DIR JOB_ID  (get writes binary to stdout)\n  pause|resume STATE_DIR\n  help"
            );
            Ok(())
        }
        ["plan"] => show(&decide(&Scenario::preset("owner")?)?),
        ["plan", p] => show(&decide(&Scenario::preset(p)?)?),
        ["plan", "--file", p] => show(&decide(&input::<Scenario>(p)?)?),
        ["replay", p] => {
            let trace = input::<Trace>(p)?;
            let reports = [
                Policy::Local,
                Policy::Single,
                Policy::Static,
                Policy::Adaptive,
            ]
            .map(|p| replay(&trace, p))
            .into_iter()
            .collect::<Result<Vec<_>, _>>()?;
            show(&reports)
        }
        #[cfg(all(target_os = "linux", target_arch = "x86_64"))]
        ["__fixture_worker"] => mesh_local::worker(),
        #[cfg(all(target_os = "linux", target_arch = "x86_64"))]
        ["init", dir] => {
            show(&mesh_local::init(std::path::Path::new(dir)).map_err(|e| e.to_string())?)
        }
        #[cfg(all(target_os = "linux", target_arch = "x86_64"))]
        ["fixture", dir, id, "--allow-synthetic-fixture"] => {
            show(&mesh_local::run(std::path::Path::new(dir), id).map_err(|e| e.to_string())?)
        }
        #[cfg(all(target_os = "linux", target_arch = "x86_64"))]
        ["status", dir, id] => {
            show(&mesh_local::status(std::path::Path::new(dir), id).map_err(|e| e.to_string())?)
        }
        #[cfg(all(target_os = "linux", target_arch = "x86_64"))]
        ["cancel", dir, id] => {
            show(&mesh_local::cancel(std::path::Path::new(dir), id).map_err(|e| e.to_string())?)
        }
        #[cfg(all(target_os = "linux", target_arch = "x86_64"))]
        ["get", dir, id] => {
            use std::io::Write;
            let bytes = mesh_local::read_result(std::path::Path::new(dir), id)
                .map_err(|e| e.to_string())?;
            std::io::stdout()
                .lock()
                .write_all(&bytes)
                .map_err(|e| e.to_string())
        }
        #[cfg(all(target_os = "linux", target_arch = "x86_64"))]
        [c @ ("pause" | "resume"), dir] => show(
            &mesh_local::set_paused(std::path::Path::new(dir), *c == "pause")
                .map_err(|e| e.to_string())?,
        ),
        _ => Err("INVALID_COMMAND_OR_PLATFORM: run mesh-net help".into()),
    }
}
fn main() {
    if let Err(e) = run(&env::args().skip(1).collect::<Vec<_>>()) {
        eprintln!("{e}");
        process::exit(2);
    }
}
