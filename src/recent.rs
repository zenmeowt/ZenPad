//! Local bounded file history. Never stores document contents.
use std::path::{Path,PathBuf};
pub const LIMIT:usize=8;
pub fn decode(mut data:&[u8])->Vec<PathBuf>{
    if data.len()<5||&data[..4]!=b"ZPR1"||data[4]as usize>LIMIT{return Vec::new();}
    let count=data[4]as usize;data=&data[5..];let mut result=Vec::new();
    for _ in 0..count{
        if data.len()<4{return Vec::new();}
        let n=u32::from_le_bytes(data[..4].try_into().unwrap())as usize;data=&data[4..];
        if n==0||n>32768||n>data.len(){return Vec::new();}
        let Ok(s)=std::str::from_utf8(&data[..n])else{return Vec::new();};
        if s.contains('\0'){return Vec::new();}let p=PathBuf::from(s);if !p.is_absolute(){return Vec::new();}
        if !result.contains(&p){result.push(p);}data=&data[n..];
    }
    if !data.is_empty(){return Vec::new();}result
}
pub fn encode(paths:&[PathBuf])->Vec<u8>{
    let mut b=b"ZPR1\0".to_vec();for p in paths.iter().take(LIMIT){
        let Some(s)=p.to_str()else{continue;};if !p.is_absolute()||s.is_empty()||s.len()>32768||s.contains('\0'){continue;}
        b.extend((s.len()as u32).to_le_bytes());b.extend(s.as_bytes());b[4]+=1;
    }b
}
pub fn record(paths:&mut Vec<PathBuf>,path:&Path){
    if !path.is_absolute()||path.to_str().is_none_or(|s|s.len()>32768||s.contains('\0')){return;}
    paths.retain(|p|p!=path);paths.insert(0,path.to_owned());paths.truncate(LIMIT);
}
#[cfg(test)]mod tests{use super::*;#[test]fn history(){let root=std::env::temp_dir();let mut p=vec![];for i in 0..20{record(&mut p,&root.join(format!("file-{i}")));}assert_eq!(p.len(),LIMIT);let old=p[2].clone();record(&mut p,&old);assert_eq!(p[0],old);assert_eq!(decode(&encode(&p)),p);assert!(decode(b"ZPR1\x09").is_empty());}}
