//! Bounded, backward-compatible session recovery. Keep one previous validated
//! snapshot; quarantine malformed snapshots rather than overwriting them.
use std::{io,path::{Path,PathBuf},time::{SystemTime,UNIX_EPOCH}};
use zenpad::{self as core,Session,MAX_SESSION};
fn previous(path:&Path)->PathBuf{path.with_file_name("session.previous.bin")}
fn read(path:&Path)->io::Result<Session>{Session::deserialize(&core::read_limited(path,MAX_SESSION)?)}
fn absent(e:&io::Error)->bool{e.kind()==io::ErrorKind::NotFound}
fn malformed(e:&io::Error)->bool{e.kind()==io::ErrorKind::InvalidData}
fn quarantine(path:&Path)->io::Result<PathBuf>{
    let stamp=SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_nanos();
    let name=path.file_name().and_then(|n|n.to_str()).ok_or_else(||io::Error::other("Invalid recovery path"))?;
    let dest=path.with_file_name(format!("{name}.invalid-{}-{stamp}.bak",std::process::id()));
    if dest.exists(){return Err(io::Error::other("Recovery quarantine already exists"));}
    std::fs::rename(path,&dest)?;Ok(dest)
}
pub struct Loaded{pub session:Option<Session>,pub fallback:bool,pub quarantined:usize}
pub fn load(path:&Path)->io::Result<Loaded>{
    let first=match read(path){
        Ok(s)=>return Ok(Loaded{session:Some(s),fallback:false,quarantined:0}),
        Err(e) if absent(&e)||malformed(&e)=>e,
        Err(e)=>return Err(e),
    };
    let backup=previous(path);
    let second=match read(&backup){
        Ok(s)=>{
            let quarantined=if malformed(&first){quarantine(path)?;1}else{0};
            return Ok(Loaded{session:Some(s),fallback:true,quarantined});
        },
        Err(e) if absent(&e)||malformed(&e)=>e,
        Err(e)=>return Err(e),
    };
    let mut quarantined=0;
    if malformed(&first){quarantine(path)?;quarantined+=1;}
    if malformed(&second){quarantine(&backup)?;quarantined+=1;}
    Ok(Loaded{session:None,fallback:false,quarantined})
}
pub fn checkpoint(path:&Path,session:&Session,rotate:bool)->io::Result<()>{
    let dir=path.parent().ok_or_else(||io::Error::other("Invalid recovery path"))?;
    std::fs::create_dir_all(dir)?;
    // Honor the existing opt-out: neither current nor previous recovery
    // should retain text once a no-restore checkpoint completes.
    if !session.restore{
        let blank=Session{dark:session.dark,wrap:session.wrap,font_size:session.font_size,mono:session.mono,restore:false,..Session::default()};
        let bytes=blank.serialize()?;
        core::atomic_write(&previous(path),&bytes)?;
        return core::atomic_write(path,&bytes);
    }
    if rotate{
        match core::read_limited(path,MAX_SESSION){
            Ok(bytes) if Session::deserialize(&bytes).is_ok()=>core::atomic_write(&previous(path),&bytes)?,
            Ok(_)=>{}, // never replace a good backup with corrupt data
            Err(e) if absent(&e)||malformed(&e)=>{},
            Err(e)=>return Err(e),
        }
    }
    core::atomic_write(path,&session.serialize()?)
}
#[cfg(test)]mod tests{
    use super::*;
    struct Fixture(PathBuf);
    impl Fixture{
        fn new()->Self{let p=std::env::temp_dir().join(format!("zenpad-recovery-{}-{}",std::process::id(),SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos()));std::fs::create_dir(&p).unwrap();Self(p)}
        fn path(&self)->PathBuf{self.0.join("session.bin")}
    }
    impl Drop for Fixture{fn drop(&mut self){let _=std::fs::remove_dir_all(&self.0);}}
    #[test]fn previous_valid_snapshot_and_corruption(){
        let f=Fixture::new();let p=f.path();let mut s=Session::default();s.docs[0].text="first".into();checkpoint(&p,&s,true).unwrap();
        s.docs[0].text="second".into();checkpoint(&p,&s,true).unwrap();
        assert_eq!(load(&p).unwrap().session.unwrap(),s);
        assert_eq!(read(&previous(&p)).unwrap().docs[0].text,"first");
        std::fs::write(&p,b"bad snapshot").unwrap();let recovered=load(&p).unwrap();
        assert!(recovered.fallback);assert_eq!(recovered.quarantined,1);assert_eq!(recovered.session.unwrap().docs[0].text,"first");assert!(!p.exists());
        assert!(std::fs::read_dir(&f.0).unwrap().flatten().any(|e|e.file_name().to_string_lossy().contains(".invalid-")));
        checkpoint(&p,&s,true).unwrap();assert_eq!(read(&previous(&p)).unwrap().docs[0].text,"first");
    }
    #[test]fn disabled_restore_does_not_retain_previous_text(){
        let f=Fixture::new();let p=f.path();let mut s=Session::default();s.docs[0].text="private".into();checkpoint(&p,&s,true).unwrap();
        s.restore=false;checkpoint(&p,&s,true).unwrap();
        for file in [p.clone(),previous(&p)]{let s=read(&file).unwrap();assert!(!s.restore);assert!(s.docs[0].text.is_empty());}
    }
    #[test]fn failed_serialization_preserves_current(){
        let f=Fixture::new();let p=f.path();let s=Session::default();checkpoint(&p,&s,true).unwrap();
        let mut invalid=s.clone();invalid.docs.clear();assert!(checkpoint(&p,&invalid,true).is_err());assert_eq!(read(&p).unwrap(),s);
    }
}
