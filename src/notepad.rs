//! Read-only migration of the user's current Notepad session.
//! Format reference: ogmini/Notepad-State-Library (README, Tabstate/Windowstate).
//! No application-hive writes, no slack-space scanning or network requests.
use std::{collections::{BTreeMap,HashSet},fs,io,path::{Path,PathBuf}};
use zenpad::{self as core,Document,Encoding,Ending,MAX_FILE,MAX_SESSION,MAX_TABS};

fn bad()->io::Error { io::Error::new(io::ErrorKind::InvalidData,"Unsupported or damaged Notepad record") }
struct Reader<'a>{ bytes:&'a [u8], pos:usize }
impl<'a> Reader<'a>{
    fn new(bytes:&'a [u8])->io::Result<Self>{if !bytes.starts_with(b"NP"){return Err(bad());}Ok(Self{bytes,pos:2})}
    fn take(&mut self,n:usize)->io::Result<&'a [u8]>{let end=self.pos.checked_add(n).ok_or_else(bad)?;let v=self.bytes.get(self.pos..end).ok_or_else(bad)?;self.pos=end;Ok(v)}
    fn byte(&mut self)->io::Result<u8>{Ok(self.take(1)?[0])}
    fn var(&mut self)->io::Result<u64>{let mut n=0u64;for i in 0..10{let b=self.byte()?;if i==9&&b>1{return Err(bad());}n|=u64::from(b&127)<<(7*i);if b&128==0{return Ok(n);}}Err(bad())}
    fn count(&mut self,max:usize)->io::Result<usize>{let v=usize::try_from(self.var()?).map_err(|_|bad())?;if v>max{return Err(bad());}Ok(v)}
    fn units(&mut self,max:usize)->io::Result<Vec<u16>>{let n=self.count(max)?;Ok(self.take(n.checked_mul(2).ok_or_else(bad)?)?.chunks_exact(2).map(|p|u16::from_le_bytes([p[0],p[1]])).collect())}
    fn crc(&mut self,start:usize)->io::Result<()> {let expected=crc32(self.bytes.get(start..self.pos).ok_or_else(bad)?);let raw:[u8;4]=self.take(4)?.try_into().map_err(|_|bad())?;if u32::from_le_bytes(raw)!=expected&&u32::from_be_bytes(raw)!=expected{return Err(bad());}Ok(())}
}
fn crc32(bytes:&[u8])->u32{let mut crc=!0u32;for &b in bytes{crc^=u32::from(b);for _ in 0..8{crc=(crc>>1)^(0xedb88320&0u32.wrapping_sub(crc&1));}}!crc}
fn guid(v:&[u8])->String{format!("{:08x}-{:04x}-{:04x}-{:02x}{:02x}-{:02x}{:02x}{:02x}{:02x}{:02x}{:02x}",u32::from_le_bytes(v[..4].try_into().unwrap()),u16::from_le_bytes(v[4..6].try_into().unwrap()),u16::from_le_bytes(v[6..8].try_into().unwrap()),v[8],v[9],v[10],v[11],v[12],v[13],v[14],v[15])}
fn guid_name(s:&str)->bool{s.len()==36&&s.bytes().enumerate().all(|(i,c)|if matches!(i,8|13|18|23){c==b'-'}else{c.is_ascii_hexdigit()})}
#[derive(Debug)]
struct Window{seq:u64,tabs:Vec<String>,active:usize}
fn window(bytes:&[u8])->io::Result<Window>{
    let mut r=Reader::new(bytes)?;let seq=r.var()?;let _size=r.var()?;r.byte()?;
    let n=r.count(4096)?;let mut tabs=Vec::with_capacity(n);
    for _ in 0..n{tabs.push(guid(r.take(16)?));}
    let active=r.count(n.max(1))?;r.take(25)?;r.crc(2)?;
    Ok(Window{seq,tabs,active})
}
#[derive(Debug)]
pub struct Imported{pub doc:Document,pub wrap:bool,pub selection:(usize,usize)}
struct Tab{path:Option<PathBuf>,encoding:Encoding,ending:Ending,wrap:bool,markdown:bool,selection:(usize,usize),units:Vec<u16>,dirty:bool}
fn options(r:&mut Reader<'_>)->io::Result<(bool,bool)>{let wrap=r.byte()?;r.take(2)?;let n=r.count(128)?;let extra=r.take(n)?;if wrap>1{return Err(bad());}Ok((wrap!=0,matches!(extra.get(2),Some(2|3))))}
fn tab(bytes:&[u8])->io::Result<Tab>{
    let mut r=Reader::new(bytes)?;r.var()?;let start=r.pos;let kind=r.var()?;
    let (path,encoding,ending)=match kind{
        0=>{r.byte()?;(None,Encoding::Utf8,Ending::CrLf)},
        1=>{
            let p=String::from_utf16(&r.units(32767)?).map_err(|_|bad())?;
            if p.contains('\0')||p.is_empty(){return Err(bad());}
            r.var()?;
            let encoding=match r.byte()?{1=>Encoding::Windows1252,2=>Encoding::Utf16Le,3=>Encoding::Utf16Be,4=>Encoding::Utf8Bom,5=>Encoding::Utf8,_=>return Err(bad())};
            let ending=match r.byte()?{1=>Ending::CrLf,2=>Ending::Cr,3=>Ending::Lf,_=>return Err(bad())};
            r.var()?;r.take(32)?;r.take(2)?;(Some(PathBuf::from(p)),encoding,ending)
        },
        _=>return Err(bad())
    };
    let a=r.count(MAX_FILE*2)?;let b=r.count(MAX_FILE*2)?;
    let(wrap,markdown)=options(&mut r)?;
    let mut units=r.units(MAX_FILE/2)?;
    let flag=r.byte()?;if flag>1{return Err(bad());}r.crc(start)?;
    let mut dirty=flag!=0;
    let mut budget=MAX_SESSION;
    while r.pos<bytes.len(){
        let start=r.pos;let position=r.count(MAX_FILE/2)?;let deleted=r.count(MAX_FILE/2)?;let added=r.units(MAX_FILE/2)?;
        r.crc(start)?;
        let end=position.checked_add(deleted).ok_or_else(bad)?;
        if end>units.len()||units.len()-deleted+added.len()>MAX_FILE/2{return Err(bad());}
        budget=budget.checked_sub(units.len()+added.len()).ok_or_else(bad)?;
        units.splice(position..end,added);
        dirty=true;
    }
    Ok(Tab{path,encoding,ending,wrap,markdown,selection:(a,b),units,dirty})
}
#[derive(Debug)]
struct TabState{seq:u64,bytes:usize,selection:(usize,usize),wrap:bool,markdown:bool}
fn state(bytes:&[u8])->io::Result<TabState>{
    let mut r=Reader::new(bytes)?;let seq=r.var()?;let kind=r.var()?;if kind<8||kind>64{return Err(bad());}
    r.byte()?;let size=r.count(MAX_SESSION)?;let a=r.count(MAX_FILE*2)?;let b=r.count(MAX_FILE*2)?;
    let(wrap,markdown)=options(&mut r)?;r.crc(2)?;Ok(TabState{seq,bytes:size,selection:(a,b),wrap,markdown})
}
fn local_document(p:&Path)->bool{
    // Accept only ordinary drive-absolute Windows paths, not UNC, devices or
    // relative paths. Reading a clean file must not contact a remote server.
    let s=p.to_string_lossy();let b=s.as_bytes();
    b.len()>3&&b[0].is_ascii_alphabetic()&&b[1]==b':'&&matches!(b[2],b'\\'|b'/')&&!s[3..].contains(':')
}
fn materialize(t:Tab)->io::Result<Imported>{
    let mut text=String::from_utf16(&t.units).map_err(|_|bad())?;
    let mut path=t.path;
    let mut dirty=t.dirty||path.is_none()&&!text.is_empty();
    if let Some(p)=path.as_ref(){
        if !local_document(p){path=None;dirty=true;}
        else if !dirty&&text.is_empty(){
            let d=Document::open(p.clone())?;
            return Ok(Imported{doc:Document{markdown:t.markdown||d.markdown,..d},wrap:t.wrap,selection:t.selection});
        }else{
            // Keep recovered edits; ZenPad will warn before overwriting a file.
            dirty=true;
        }
    }
    if text.contains('\0')||text.len()>MAX_FILE{return Err(bad());}
    if path.is_none()&&text.is_empty(){text.clear();}
    let ending=if path.is_none(){core::detect_ending(&text)}else{t.ending};
    let markdown=t.markdown||path.as_ref().and_then(|p|p.extension()).is_some_and(|x|x.eq_ignore_ascii_case("md"));
    Ok(Imported{doc:Document{path,text,encoding:t.encoding,ending,dirty,markdown},wrap:t.wrap,selection:t.selection})
}
pub struct ImportReport{pub tabs:Vec<Imported>,pub skipped:usize,pub active:usize,pub windows:usize,pub fallback:bool,pub candidates:usize,pub window_files:usize}
pub fn read_session(root:&Path,limit:usize)->io::Result<ImportReport>{read_session_mode(root,limit,false)}
pub fn read_session_mode(root:&Path,limit:usize,allow_fallback:bool)->io::Result<ImportReport>{
    let mut windows:BTreeMap<String,Window>=BTreeMap::new();let mut skipped=0usize;let mut window_files=0usize;
    for entry in fs::read_dir(root.join("WindowState")).into_iter().flatten().take(1024){
        let Ok(e)=entry else{skipped+=1;continue};
        if !e.file_type().is_ok_and(|t|t.is_file()){continue;}
        let name=e.file_name().to_string_lossy().to_ascii_lowercase();
        let Some(stem)=name.strip_suffix(".0.bin").or_else(||name.strip_suffix(".1.bin"))else{continue};
        if !guid_name(stem){continue;}
        window_files+=1;
        match core::read_limited(&e.path(),1024*1024).and_then(|b|window(&b)){
            Ok(w)=>{if windows.get(stem).is_none_or(|old|old.seq<w.seq){windows.insert(stem.to_owned(),w);}},
            Err(_)=>skipped+=1
        }
    }
    let window_count=windows.len();
    let dir=root.join("TabState");
    let mut candidates:Vec<String>=Vec::new();
    for entry in fs::read_dir(&dir)?.take(4096){
        let Ok(e)=entry else{continue};
        if !e.file_type().is_ok_and(|t|t.is_file()){continue;}
        let name=e.file_name().to_string_lossy().to_ascii_lowercase();
        if let Some(stem)=name.strip_suffix(".bin"){if guid_name(stem){candidates.push(stem.to_owned());}}
    }
    candidates.sort();candidates.dedup();
    let fallback=windows.values().all(|w|w.tabs.is_empty())&&allow_fallback;
    if fallback{windows.insert(String::new(),Window{seq:0,tabs:candidates.clone(),active:0});}
    let mut seen=HashSet::new();let mut tabs=Vec::new();let mut active=0;let mut total=0usize;let mut scanned=0usize;
    for w in windows.values(){for(i,g)in w.tabs.iter().enumerate(){
        scanned+=1;if scanned>4096{break;}
        if !seen.insert(g.clone()){continue;}
        if tabs.len()>=limit.min(MAX_TABS){skipped+=1;continue;}
        let result=(||{
            let bytes=core::read_limited(&dir.join(format!("{g}.bin")),MAX_SESSION)?;
            let mut t=tab(&bytes)?;
            let state=(0..=1).filter_map(|i|core::read_limited(&dir.join(format!("{g}.{i}.bin")),65536).ok().and_then(|b|state(&b).ok())).filter(|s|s.bytes==bytes.len()).max_by_key(|s|s.seq);
            if let Some(s)=state{t.selection=s.selection;t.wrap=s.wrap;t.markdown=s.markdown;}
            let mut result=materialize(t)?;
            if fallback{result.doc.path=None;result.doc.dirty=!result.doc.text.is_empty();}
            Ok::<Imported,io::Error>(result)
        })();
        match result{
            Ok(t) if total.saturating_add(t.doc.text.len())<=MAX_SESSION/2=>{total+=t.doc.text.len();if i==w.active{active=tabs.len();}tabs.push(t);},
            _=>skipped+=1
        }
    }}
    Ok(ImportReport{tabs,skipped,active,windows:window_count,fallback,candidates:candidates.len(),window_files})
}
#[cfg(test)]
mod tests{
    use super::*;
    fn checksum(b:&mut Vec<u8>,start:usize){let crc=crc32(&b[start..]);b.extend(crc.to_le_bytes());}
    fn fixture()->Vec<u8>{let mut b=vec![b'N',b'P',0,0,1,0,0,1,0,0,0,3];for c in "abc".encode_utf16(){b.extend(c.to_le_bytes());}b.push(1);checksum(&mut b,3);b}
    #[test] fn crc_standard(){assert_eq!(crc32(b"123456789"),0xcbf43926);}
    #[test] fn edits_replayed(){let mut b=fixture();let start=b.len();b.extend([1,1,2,b'X',0,b'Y',0]);checksum(&mut b,start);let t=materialize(tab(&b).unwrap()).unwrap();assert_eq!(t.doc.text,"aXYc");assert!(t.doc.dirty&&t.wrap);}
    #[test] fn corrupt_rejected(){let mut b=fixture();b[12]^=1;assert!(tab(&b).is_err());for n in 0..b.len(){assert!(tab(&b[..n]).is_err());}}
    #[test] fn invalid_edit_rejected(){let mut b=fixture();let start=b.len();b.extend([100,0,0]);checksum(&mut b,start);assert!(tab(&b).is_err());}
    #[test] fn windows_guid_order(){let mut b=vec![b'N',b'P',1,0,0,1];b.extend([0;16]);b.push(0);b.extend([0;25]);checksum(&mut b,2);let w=window(&b).unwrap();assert_eq!(w.tabs,vec!["00000000-0000-0000-0000-000000000000"]);assert_eq!(w.active,0);}
}

#[cfg(any(windows,test))]
pub fn smoke_fixture(root:&Path)->io::Result<()>{
    let tabs=root.join("TabState");let windows=root.join("WindowState");
    fs::create_dir_all(&tabs)?;fs::create_dir_all(&windows)?;
    for (i,value) in [(1u8,"first synthetic tab"),(2u8,"second synthetic tab")]{
        let id=[i;16];let mut b=vec![b'N',b'P',0,0,1,0,0,1,0,0,0,value.encode_utf16().count()as u8];
        for u in value.encode_utf16(){b.extend(u.to_le_bytes());}
        b.push(1);let sum=crc32(&b[3..]);b.extend(sum.to_le_bytes());
        fs::write(tabs.join(format!("{}.bin",guid(&id))),b)?;
        let mut w=vec![b'N',b'P',1,0,0,1];w.extend(id);w.push(0);w.extend([0;25]);let sum=crc32(&w[2..]);w.extend(sum.to_le_bytes());
        fs::write(windows.join(format!("{}.0.bin",guid(&id))),w)?;
    }Ok(())
}

#[cfg(test)]
#[test]
fn fallback_requires_explicit_opt_in(){
    let root=std::env::temp_dir().join(format!("zenpad-fallback-{}",std::process::id()));
    let _=fs::remove_dir_all(&root);
    smoke_fixture(&root).unwrap();
    fs::remove_dir_all(root.join("WindowState")).unwrap();
    let report=read_session(&root,MAX_TABS).unwrap();
    assert_eq!(report.candidates,2);assert!(report.tabs.is_empty());assert!(!report.fallback);
    let report=read_session_mode(&root,MAX_TABS,true).unwrap();
    assert!(report.fallback);assert_eq!(report.tabs.len(),2);assert!(report.tabs.iter().all(|t|t.doc.path.is_none()&&t.doc.dirty));
    fs::remove_dir_all(root).unwrap();
}
