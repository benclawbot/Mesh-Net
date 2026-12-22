use mesh_core::{Scenario,decide};use mesh_sim::{Policy,Trace,replay};use std::io::Read;use std::{env,fs,process};
fn input<T:serde::de::DeserializeOwned>(path:&str)->Result<T,String>{let mut b=Vec::new();fs::File::open(path).map_err(|e|e.to_string())?.take(65537).read_to_end(&mut b).map_err(|e|e.to_string())?;if b.len()>65536{return Err("CONTROL_RECORD_TOO_LARGE".into())}serde_json::from_slice(&b).map_err(|e|e.to_string())}
fn show(x:&impl serde::Serialize)->Result<(),String>{println!("{}",serde_json::to_string_pretty(x).map_err(|e|e.to_string())?);Ok(())}
fn run(args:&[String])->Result<(),String>{let a:Vec<&str>=args.iter().map(String::as_str).collect();match a.as_slice(){
 []|["help"]|["--help"]=>{println!("Mesh-Net | synthetic feasibility lab; no network service\n  plan [owner|lab3|lab5|tiny|boundary|cold|small-graph|full|mandatory]\n  plan --file SCENARIO.json\n  replay TRACE.json\n  help");Ok(())},
 ["plan"]=>show(&decide(&Scenario::preset("owner")?)?),
 ["plan",p]=>show(&decide(&Scenario::preset(p)?)?),
 ["plan","--file",p]=>show(&decide(&input::<Scenario>(p)?)?),
 ["replay",p]=>{let trace=input::<Trace>(p)?;let reports=[Policy::Local,Policy::Single,Policy::Static,Policy::Adaptive].map(|p|replay(&trace,p)).into_iter().collect::<Result<Vec<_>,_>>()?;show(&reports)},
 _=>Err("INVALID_COMMAND: run mesh-net help".into())}}
fn main(){if let Err(e)=run(&env::args().skip(1).collect::<Vec<_>>()){eprintln!("{e}");process::exit(2);}}
