mod mcp_server;
mod mechbot_crypt;
use serde::{Deserialize, Serialize};
use std::{env, fs, io, path::PathBuf, time::{SystemTime, UNIX_EPOCH}};

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Mission {
    id: u64,
    title: String,
    status: String,
    created_at: u64,
    completed_at: Option<u64>,
}

pub(crate) fn now() -> u64 { SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs() }
fn ledger_path() -> PathBuf {
    env::var_os("DK_CRYPT_FILE").map(PathBuf::from).unwrap_or_else(|| PathBuf::from("missions.json"))
}
fn load(path: &PathBuf) -> io::Result<Vec<Mission>> {
    if !path.exists() { return Ok(Vec::new()); }
    let s=fs::read_to_string(path)?;
    serde_json::from_str(&s).map_err(|e| io::Error::new(io::ErrorKind::InvalidData,e))
}
fn save(path: &PathBuf, missions: &[Mission]) -> io::Result<()> {
    if let Some(parent)=path.parent() { if !parent.as_os_str().is_empty(){fs::create_dir_all(parent)?;} }
    let data=serde_json::to_string_pretty(missions).map_err(io::Error::other)?;
    let tmp=path.with_extension("json.tmp");
    fs::write(&tmp,data)?;
    fs::rename(tmp,path)?;
    Ok(())
}
fn usage(){println!("Crypt — Death Knight mission ledger\n\nUsage:\n  crypt add <title>\n  crypt list\n  crypt complete <id>\n  crypt help\n\nSet DK_CRYPT_FILE to override the ledger location.");}
fn run(args: &[String], path: &PathBuf) -> Result<String,String> {
    match args.first().map(String::as_str) {
        Some("add") if args.len()>1 => {
            let mut ms=load(path).map_err(|e|e.to_string())?;
            let id=ms.iter().map(|m|m.id).max().unwrap_or(0)+1;
            let title=args[1..].join(" ");
            ms.push(Mission{id,title: title.clone(),status:"open".into(),created_at:now(),completed_at:None});
            save(path,&ms).map_err(|e|e.to_string())?;
            Ok(format!("Created mission #{id}: {title}"))
        },
        Some("list") => {
            let ms=load(path).map_err(|e|e.to_string())?;
            if ms.is_empty(){return Ok("No missions. Add one with: crypt add <title>".into());}
            Ok(ms.iter().map(|m|format!("#{:<4} [{}] {}{}",m.id,m.status,m.title, if m.completed_at.is_some() {" (completed)"} else {""})).collect::<Vec<_>>().join("\n"))
        },
        Some("complete") if args.len()==2 => {
            let id=args[1].parse::<u64>().map_err(|_|"ID must be a number".to_string())?;
            let mut ms=load(path).map_err(|e|e.to_string())?;
            let m=ms.iter_mut().find(|m|m.id==id).ok_or_else(||format!("Mission #{id} not found"))?;
            if m.status=="completed" {return Ok(format!("Mission #{id} is already complete."));}
            m.status="completed".into(); m.completed_at=Some(now());
            let title=m.title.clone();
            save(path,&ms).map_err(|e|e.to_string())?;
            Ok(format!("Completed mission #{id}: {title}"))
        },
        Some("mcp-serve") => {
            let bind = args.get(1).cloned().unwrap_or_else(|| "127.0.0.1:8090".into());
            mcp_server::serve(&bind, path, |p, t| {
                run(&["add".into(), t.into()], &p.to_path_buf())
            })?;
            Ok(String::new())
        },
        Some("help")|None=>{usage();Ok(String::new())},
        Some("add")=>Err("Provide a mission title.".into()),
        Some("complete")=>Err("Usage: crypt complete <id>".into()),
        Some(other)=>Err(format!("Unknown command: {other}. Try crypt help.")),
    }
}
fn main(){
    let args:Vec<String>=env::args().skip(1).collect();
    match run(&args,&ledger_path()){Ok(s)=>if !s.is_empty(){println!("{s}")},Err(e)=>{eprintln!("Error: {e}");std::process::exit(2)}}
}
#[cfg(test)]
mod tests{
 use super::*;
 fn temp()->PathBuf { use std::sync::atomic::{AtomicU64,Ordering}; static NEXT:AtomicU64=AtomicU64::new(0); env::temp_dir().join(format!("crypt-test-{}-{}.json",std::process::id(),NEXT.fetch_add(1,Ordering::Relaxed))) }
 #[test] fn creates_lists_and_completes(){let p=temp();let _=fs::remove_file(&p);
 let a=run(&["add".into(),"test mission".into()],&p).unwrap();assert!(a.contains("#1"));
 assert!(run(&["list".into()],&p).unwrap().contains("test mission"));
 run(&["complete".into(),"1".into()],&p).unwrap();
 assert!(run(&["list".into()],&p).unwrap().contains("completed"));
 let _=fs::remove_file(&p);}
 #[test] fn rejects_unknown_id(){let p=temp();let _=fs::remove_file(&p);assert!(run(&["complete".into(),"404".into()],&p).is_err());}
}
