//! Text and session primitives shared by the native UI and unit tests.
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};

pub const MAX_FILE: usize = 16 * 1024 * 1024;
pub const MAX_SESSION: usize = 64 * 1024 * 1024;
pub const MAX_TABS: usize = 64;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Encoding { Utf8, Utf8Bom, Utf16Le, Utf16Be, Windows1252 }
impl Encoding {
    pub fn label(self) -> &'static str { match self { Self::Utf8=>"UTF-8", Self::Utf8Bom=>"UTF-8 BOM", Self::Utf16Le=>"UTF-16 LE", Self::Utf16Be=>"UTF-16 BE", Self::Windows1252=>"Windows-1252" } }
    fn from_id(id: u8) -> io::Result<Self> { match id {0=>Ok(Self::Utf8),1=>Ok(Self::Utf8Bom),2=>Ok(Self::Utf16Le),3=>Ok(Self::Utf16Be),4=>Ok(Self::Windows1252),_=>Err(invalid("Unknown encoding"))} }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ending { CrLf, Lf, Cr, Mixed }
impl Ending {
    pub fn label(self) -> &'static str { match self { Self::CrLf=>"Windows (CRLF)",Self::Lf=>"Unix (LF)",Self::Cr=>"Mac (CR)",Self::Mixed=>"Mixed endings" } }
    fn from_id(id:u8)->io::Result<Self>{match id{0=>Ok(Self::CrLf),1=>Ok(Self::Lf),2=>Ok(Self::Cr),3=>Ok(Self::Mixed),_=>Err(invalid("Unknown line ending"))}}
}
fn invalid(s: &str) -> io::Error { io::Error::new(io::ErrorKind::InvalidData,s) }
const CP: [char; 32] = ['€','\u{81}','‚','ƒ','„','…','†','‡','ˆ','‰','Š','‹','Œ','\u{8d}','Ž','\u{8f}','\u{90}','‘','’','“','”','•','–','—','˜','™','š','›','œ','\u{9d}','ž','Ÿ'];
pub fn decode(bytes: &[u8]) -> io::Result<(String, Encoding)> {
    let (text, enc) = if let Some(b)=bytes.strip_prefix(&[0xef,0xbb,0xbf]) { (std::str::from_utf8(b).map_err(|_|invalid("Invalid UTF-8 BOM file"))?.to_owned(),Encoding::Utf8Bom) }
    else if bytes.starts_with(&[0xff,0xfe]) || bytes.starts_with(&[0xfe,0xff]) {
        let le=bytes[0]==0xff; let b=&bytes[2..]; if b.len()%2!=0 {return Err(invalid("Odd UTF-16 byte length"));}
        let v:Vec<u16>=b.chunks_exact(2).map(|x|if le{u16::from_le_bytes([x[0],x[1]])}else{u16::from_be_bytes([x[0],x[1]])}).collect();
        (String::from_utf16(&v).map_err(|_|invalid("Invalid UTF-16"))?,if le{Encoding::Utf16Le}else{Encoding::Utf16Be})
    } else if let Ok(s)=std::str::from_utf8(bytes) {(s.to_owned(),Encoding::Utf8)}
    else {(bytes.iter().map(|&b|if (0x80..=0x9f).contains(&b){CP[(b-0x80)as usize]}else{char::from(b)}).collect(),Encoding::Windows1252)};
    if text.contains('\0') { return Err(invalid("Binary/NUL text cannot be edited safely")); }
    Ok((text,enc))
}
pub fn encode(text:&str, enc:Encoding)->io::Result<Vec<u8>>{
    if text.contains('\0'){return Err(invalid("NUL in text"));}
    let mut b=Vec::new(); match enc {
        Encoding::Utf8=>b.extend_from_slice(text.as_bytes()), Encoding::Utf8Bom=>{b.extend([0xef,0xbb,0xbf]);b.extend_from_slice(text.as_bytes());},
        Encoding::Utf16Le|Encoding::Utf16Be=>{let le=enc==Encoding::Utf16Le;b.extend(if le{[0xff,0xfe]}else{[0xfe,0xff]});for u in text.encode_utf16(){b.extend(if le{u.to_le_bytes()}else{u.to_be_bytes()});}},
        Encoding::Windows1252=>{for c in text.chars(){let n=c as u32;if n<=0x7f||(0xa0..=0xff).contains(&n){b.push(n as u8)}else if let Some(i)=CP.iter().position(|&x|x==c){b.push(0x80+i as u8)}else{return Err(invalid("Character cannot be represented in Windows-1252; choose UTF-8"));}}}
    } Ok(b)
}
pub fn detect_ending(text:&str)->Ending { let(mut crlf,mut lf,mut cr)=(0,0,0);let mut it=text.bytes().peekable();while let Some(c)=it.next(){if c==b'\r'{if it.peek()==Some(&b'\n'){it.next();crlf+=1;}else{cr+=1;}}else if c==b'\n'{lf+=1;}}if [crlf,lf,cr].iter().filter(|&&n|n>0).count()>1{Ending::Mixed}else if lf>0{Ending::Lf}else if cr>0{Ending::Cr}else{Ending::CrLf} }
pub fn normalize(text:&str,ending:Ending)->String{let t=text.replace("\r\n","\n").replace('\r',"\n");match ending{Ending::CrLf|Ending::Mixed=>t.replace('\n',"\r\n"),Ending::Cr=>t.replace('\n',"\r"),Ending::Lf=>t}}
pub fn read_limited(path:&Path,max:usize)->io::Result<Vec<u8>>{let mut b=Vec::new();std::fs::File::open(path)?.take((max+1)as u64).read_to_end(&mut b)?;if b.len()>max{return Err(invalid("File exceeds the size limit"));}Ok(b)}
/// Temporary file in the same directory, then atomic replacement. No delete-first fallback.
pub fn atomic_write(path:&Path, bytes:&[u8])->io::Result<()> {
    let dir=path.parent().filter(|p|!p.as_os_str().is_empty()).unwrap_or(Path::new("."));
    let mut temp=None;for i in 0..100 {let p=dir.join(format!(".zenpad-{}-{}.tmp",std::process::id(),i));match std::fs::OpenOptions::new().write(true).create_new(true).open(&p){Ok(f)=>{temp=Some((p,f));break;},Err(e) if e.kind()==io::ErrorKind::AlreadyExists=>{},Err(e)=>return Err(e)}}
    let(p,mut f)=temp.ok_or_else(||io::Error::new(io::ErrorKind::AlreadyExists,"Cannot reserve temporary file"))?;
    let result=(||{f.write_all(bytes)?;f.sync_all()?;drop(f);replace(&p,path)})();if result.is_err(){let _=std::fs::remove_file(&p);}result
}
#[cfg(not(windows))]fn replace(from:&Path,to:&Path)->io::Result<()>{std::fs::rename(from,to)}
#[cfg(windows)]fn replace(from:&Path,to:&Path)->io::Result<()>{use std::os::windows::ffi::OsStrExt;#[link(name="kernel32")]extern "system"{fn MoveFileExW(a:*const u16,b:*const u16,flags:u32)->i32;}let a:Vec<u16>=from.as_os_str().encode_wide().chain(Some(0)).collect();let b:Vec<u16>=to.as_os_str().encode_wide().chain(Some(0)).collect();if unsafe{MoveFileExW(a.as_ptr(),b.as_ptr(),0x1|0x8)}==0{Err(io::Error::last_os_error())}else{Ok(())}}
#[derive(Clone,Debug,PartialEq,Eq)]pub struct Document{pub path:Option<PathBuf>,pub text:String,pub encoding:Encoding,pub ending:Ending,pub dirty:bool,pub markdown:bool}
impl Default for Document{fn default()->Self{Self{path:None,text:String::new(),encoding:Encoding::Utf8,ending:Ending::CrLf,dirty:false,markdown:false}}}
impl Document{pub fn open(path:PathBuf)->io::Result<Self>{let bytes=read_limited(&path,MAX_FILE)?;let(text,encoding)=decode(&bytes)?;let ending=detect_ending(&text);let markdown=path.extension().is_some_and(|x|x.eq_ignore_ascii_case("md"));Ok(Self{path:Some(path),text,encoding,ending,dirty:false,markdown})}pub fn title(&self)->String{self.path.as_ref().and_then(|p|p.file_name()).map(|s|s.to_string_lossy().into_owned()).unwrap_or_else(||"Untitled".to_owned())}pub fn save(&mut self,path:PathBuf)->io::Result<()>{if self.ending==Ending::Mixed{return Err(invalid("Choose a line ending before saving mixed-ending edits"));}let bytes=encode(&normalize(&self.text,self.ending),self.encoding)?;if bytes.len()>MAX_FILE{return Err(invalid("Encoded document exceeds limit"));}atomic_write(&path,&bytes)?;self.path=Some(path);self.dirty=false;Ok(())}}
#[derive(Clone,Debug,PartialEq,Eq)]pub struct Session{pub docs:Vec<Document>,pub active:usize,pub dark:bool,pub wrap:bool,pub font_size:u16,pub mono:bool,pub restore:bool}
impl Default for Session{fn default()->Self{Self{docs:vec![Document::default()],active:0,dark:true,wrap:true,font_size:12,mono:true,restore:true}}}
fn put(out:&mut Vec<u8>,s:&str)->io::Result<()>{let n=u32::try_from(s.len()).map_err(|_|invalid("String too long"))?;if out.len().saturating_add(s.len()+4)>MAX_SESSION{return Err(invalid("Session exceeds limit"));}out.extend(n.to_le_bytes());out.extend(s.as_bytes());Ok(())}
fn take<'a>(b:&mut &'a[u8],n:usize)->io::Result<&'a[u8]>{if n>b.len(){return Err(invalid("Truncated session"));}let(a,c)=b.split_at(n);*b=c;Ok(a)}
fn get(b:&mut &[u8])->io::Result<String>{let n=u32::from_le_bytes(take(b,4)?.try_into().unwrap())as usize;String::from_utf8(take(b,n)?.to_vec()).map_err(|_|invalid("Invalid session UTF-8"))}
impl Session{pub fn serialize(&self)->io::Result<Vec<u8>>{if self.docs.is_empty()||self.docs.len()>MAX_TABS||self.active>=self.docs.len(){return Err(invalid("Invalid session tabs"));}let mut b=b"ZP01".to_vec();b.extend([self.docs.len()as u8,self.active as u8,self.dark as u8,self.wrap as u8,self.mono as u8,self.restore as u8]);b.extend(self.font_size.to_le_bytes());for d in &self.docs{b.extend([d.encoding as u8,d.ending as u8,d.dirty as u8,d.markdown as u8]);let path=match &d.path{Some(p)=>p.to_str().ok_or_else(||invalid("Non-Unicode path cannot be recovered"))?,None=>""};put(&mut b,path)?;put(&mut b,&d.text)?;}Ok(b)}pub fn deserialize(mut b:&[u8])->io::Result<Self>{if b.len()>MAX_SESSION||take(&mut b,4)?!=b"ZP01"{return Err(invalid("Invalid session version"));}let h=take(&mut b,8)?;let count=h[0]as usize;let active=h[1]as usize;let font_size=u16::from_le_bytes([h[6],h[7]]);if count==0||count>MAX_TABS||active>=count||!(8..=36).contains(&font_size)||h[2..6].iter().any(|&x|x>1){return Err(invalid("Invalid session header"));}let mut docs=Vec::new();for _ in 0..count{let d=take(&mut b,4)?;if d[2]>1||d[3]>1{return Err(invalid("Invalid document flags"));}let path=get(&mut b)?;let text=get(&mut b)?;if text.contains('\0')||text.len()>MAX_FILE*3||path.contains('\0'){return Err(invalid("Invalid recovered document"));}docs.push(Document{path:if path.is_empty(){None}else{Some(PathBuf::from(path))},text,encoding:Encoding::from_id(d[0])?,ending:Ending::from_id(d[1])?,dirty:d[2]!=0,markdown:d[3]!=0});}if !b.is_empty(){return Err(invalid("Trailing session data"));}Ok(Self{docs,active,dark:h[2]!=0,wrap:h[3]!=0,font_size,mono:h[4]!=0,restore:h[5]!=0})}}
pub fn wrap_markup(text:&str,left:&str,right:&str)->String{format!("{left}{text}{right}")}
#[cfg(test)]mod tests{use super::*;#[test]fn encodings(){for enc in [Encoding::Utf8,Encoding::Utf8Bom,Encoding::Utf16Le,Encoding::Utf16Be,Encoding::Windows1252]{let s="Café € —\r\nTest";assert_eq!(decode(&encode(s,enc).unwrap()).unwrap(),(s.to_string(),enc));}assert!(encode("日本",Encoding::Windows1252).is_err());assert!(decode(&[0,1]).is_err());}#[test]fn endings(){assert_eq!(detect_ending("a\r\nb\nc"),Ending::Mixed);assert_eq!(normalize("a\rb\n",Ending::CrLf),"a\r\nb\r\n");assert_eq!(normalize("a\r\nb",Ending::Lf),"a\nb");}#[test]fn session_roundtrip(){let mut s=Session::default();s.docs[0].text="Hello 日本".into();s.docs[0].dirty=true;s.docs.push(Document::default());s.active=1;assert_eq!(Session::deserialize(&s.serialize().unwrap()).unwrap(),s);assert!(Session::deserialize(b"ZP01").is_err());let mut b=s.serialize().unwrap();b.push(0);assert!(Session::deserialize(&b).is_err());}#[test]fn atomic_save(){let root=std::env::temp_dir().join(format!("zenpad-test-{}",std::process::id()));std::fs::create_dir_all(&root).unwrap();let p=root.join("text.txt");atomic_write(&p,b"first").unwrap();atomic_write(&p,b"second").unwrap();assert_eq!(read_limited(&p,6).unwrap(),b"second");assert!(read_limited(&p,5).is_err());let _=std::fs::remove_dir_all(root);}#[test]fn markdown(){assert_eq!(wrap_markup("word","**","**"),"**word**");}}
