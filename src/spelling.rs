//! Minimal RAII wrapper around the native Windows Spell Checking API.
//! Interfaces and method order follow the Windows SDK spellcheck.h / IEnumString.
//! No network client, third-party dictionary, or account is used by ZenPad.
use std::{ffi::c_void,ptr};
type P=*mut c_void;
type Hr=i32;
#[repr(C)]struct Guid{a:u32,b:u16,c:u16,d:[u8;8]}
const CLASS:Guid=Guid{a:0x7ab36653,b:0x1796,c:0x484b,d:[0xbd,0xfa,0xe7,0x4f,0x1d,0xb7,0xc1,0xdc]};
const FACTORY:Guid=Guid{a:0x8e018a9d,b:0x2415,c:0x4677,d:[0xbf,0x08,0x79,0x4e,0xa6,0x1f,0x94,0xbb]};
#[link(name="ole32")]extern "system"{
    fn CoInitializeEx(reserved:P,mode:u32)->Hr;
    fn CoUninitialize();
    fn CoCreateInstance(clsid:*const Guid,outer:P,context:u32,iid:*const Guid,out:*mut P)->Hr;
    fn CoTaskMemFree(p:P);
}
#[link(name="kernel32")]extern "system"{fn GetUserDefaultLocaleName(name:*mut u16,count:i32)->i32;}
struct Apartment(bool);
impl Apartment{
    fn new()->Result<Self,String>{
        let hr=unsafe{CoInitializeEx(ptr::null_mut(),2)};
        if hr>=0{Ok(Self(true))}else if hr as u32==0x80010106{Ok(Self(false))}else{Err(format!("Windows COM unavailable ({hr:08x})"))}
    }
}
impl Drop for Apartment{fn drop(&mut self){if self.0{unsafe{CoUninitialize()}}}}
struct Com(P);
impl Com{
    unsafe fn slot(&self,index:usize)->P{*(*(self.0 as *const *const P)).add(index)}
    fn from_result(hr:Hr,p:P)->Result<Self,String>{
        if hr>=0&&!p.is_null(){Ok(Self(p))}else{if !p.is_null(){drop(Self(p));}Err(format!("Windows spelling service error ({hr:08x})"))}
    }
}
impl Drop for Com{fn drop(&mut self){unsafe{let release:unsafe extern "system" fn(P)->u32=std::mem::transmute(self.slot(2));release(self.0);}}}
fn wide(s:&str)->Vec<u16>{s.encode_utf16().chain(Some(0)).collect()}
fn valid(hr:Hr)->Result<(),String>{if hr>=0{Ok(())}else{Err(format!("Windows spelling service error ({hr:08x})"))}}
unsafe fn owned_string(p:*mut u16)->String{
    if p.is_null(){return String::new();}
    let mut n=0;while n<4096&&*p.add(n)!=0{n+=1;}
    let s=String::from_utf16_lossy(std::slice::from_raw_parts(p,n));CoTaskMemFree(p.cast());s
}
pub fn language(choice:u8)->String{
    match choice{1=>"en-US".into(),2=>"en-GB".into(),_=>{
        let mut b=[0u16;85];let n=unsafe{GetUserDefaultLocaleName(b.as_mut_ptr(),b.len()as i32)};
        if n>1&&n as usize<=b.len(){String::from_utf16_lossy(&b[..n as usize-1])}else{"en-US".into()}
    }}
}
pub struct Error{pub start:usize,pub end:usize,pub action:u32,pub replacement:String}
pub struct Checker{object:Com,_apartment:Apartment}
impl Checker{
    pub fn open(choice:u8)->Result<Self,String>{
        let apartment=Apartment::new()?;
        unsafe{
            let mut p=ptr::null_mut();let hr=CoCreateInstance(&CLASS,ptr::null_mut(),1,&FACTORY,&mut p);let factory=Com::from_result(hr,p)?;
            let create:unsafe extern "system" fn(P,*const u16,*mut P)->Hr=std::mem::transmute(factory.slot(5));
            let primary=language(choice);let mut tags=vec![primary.clone()];
            if choice==0&&primary.starts_with("en-")&&primary!="en-US"{tags.push("en-US".into());}
            for tag in tags{
                let mut p=ptr::null_mut();let hr=create(factory.0,wide(&tag).as_ptr(),&mut p);
                if let Ok(object)=Com::from_result(hr,p){return Ok(Self{object,_apartment:apartment});}
            }
            Err(format!("No Windows spelling dictionary for {primary}. Install its typing features in Windows Settings, or change ZenPad's spelling language."))
        }
    }
    pub fn first(&self,text:&str)->Result<Option<Error>,String>{
        if text.contains('\0')||text.encode_utf16().count()>8192{return Err("Choose a shorter text selection.".into());}
        unsafe{
            let mut p=ptr::null_mut();
            let check:unsafe extern "system" fn(P,*const u16,*mut P)->Hr=std::mem::transmute(self.object.slot(4));
            let hr=check(self.object.0,wide(text).as_ptr(),&mut p);
            let errors=Com::from_result(hr,p)?;
            let next:unsafe extern "system" fn(P,*mut P)->Hr=std::mem::transmute(errors.slot(3));
            let mut p=ptr::null_mut();let hr=next(errors.0,&mut p);
            if hr==1&&p.is_null(){return Ok(None);}
            let e=Com::from_result(hr,p)?;
            let mut start=0u32;let mut len=0u32;let mut action=0u32;
            let get=|slot:usize,value:*mut u32|{let call:unsafe extern "system" fn(P,*mut u32)->Hr=std::mem::transmute(e.slot(slot));valid(call(e.0,value))};
            get(3,&mut start)?;get(4,&mut len)?;get(5,&mut action)?;
            let end=start.checked_add(len).ok_or("Invalid spelling range")? as usize;
            let units:Vec<u16>=text.encode_utf16().collect();
            if len==0||end>units.len()||String::from_utf16(&units[start as usize..end]).is_err(){return Err("Invalid spelling range".into());}
            let replacement=if action==2{
                let get:unsafe extern "system" fn(P,*mut *mut u16)->Hr=std::mem::transmute(e.slot(6));
                let mut value=ptr::null_mut();let hr=get(e.0,&mut value);let s=owned_string(value);valid(hr)?;s
            }else{String::new()};
            Ok(Some(Error{start:start as usize,end,action,replacement}))
        }
    }
    pub fn suggestions(&self,word:&str)->Result<Vec<String>,String>{
        unsafe{
            let mut p=ptr::null_mut();let suggest:unsafe extern "system" fn(P,*const u16,*mut P)->Hr=std::mem::transmute(self.object.slot(5));
            let hr=suggest(self.object.0,wide(word).as_ptr(),&mut p);let strings=Com::from_result(hr,p)?;
            let next:unsafe extern "system" fn(P,u32,*mut *mut u16,*mut u32)->Hr=std::mem::transmute(strings.slot(3));
            let mut result=Vec::new();
            for _ in 0..8{let mut p=ptr::null_mut();let mut count=0;let hr=next(strings.0,1,&mut p,&mut count);let s=owned_string(p);valid(hr)?;if count==0{break;}if !s.is_empty()&&s.chars().count()<=100&&!s.chars().any(char::is_control)&&!result.contains(&s){result.push(s);}}
            Ok(result)
        }
    }
}
// A conservative opt-in policy: never assume the first suggestion is correct.
pub fn auto_replacement(word:&str,choice:u8)->Option<String>{
    let c=Checker::open(choice).ok()?;let e=c.first(word).ok()??;
    if e.start!=0||e.end!=word.encode_utf16().count(){return None;}
    let result=if e.action==2{e.replacement}else{
        // Only unambiguous common English transpositions, and only when the
        // installed dictionary also marks the token and suggests this repair.
        if !language(choice).starts_with("en-"){return None;}
        let expected=match word{"teh"=>"the","adn"=>"and","thier"=>"their","recieve"=>"receive","definately"=>"definitely","seperate"=>"separate",_=>return None};
        if c.suggestions(word).ok()?.iter().any(|s|s==expected){expected.into()}else{return None;}
    };
    if result==word||result.is_empty()||result.len()>64||!result.bytes().all(|b|b.is_ascii_alphabetic()){None}else{Some(result)}
}
#[cfg(test)]mod tests{
    use super::*;
    #[test]fn native_dictionary_if_installed(){
        let Ok(c)=Checker::open(1)else{eprintln!("No en-US spelling provider on runner; native dictionary check skipped");return;};
        assert!(c.first("hello").unwrap().is_none());
        let e=c.first("teh").unwrap().expect("known typo");assert_eq!((e.start,e.end),(0,3));
        if e.action==1{assert!(c.suggestions("teh").unwrap().iter().any(|s|s.eq_ignore_ascii_case("the")));}
    }
}
