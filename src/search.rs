//! Logical line positions and literal search in native UTF-16 coordinates.
pub fn line_offset(text:&str,line:usize)->Option<usize>{
    if line==0{return None;}if line==1{return Some(0);}
    let(mut row,mut offset)=(1,0);
    for c in text.chars(){offset+=c.len_utf16();if c=='\n'{row+=1;if row==line{return Some(offset);}}}None
}
pub fn line_count(text:&str)->usize{text.bytes().filter(|&b|b==b'\n').count()+1}
pub struct Hit{pub start:usize,pub end:usize,pub number:usize,pub total:usize}
pub fn find(text:&str,query:&str,sel:(usize,usize),previous:bool)->Option<Hit>{
    if query.is_empty(){return None;}
    let needle:Vec<u16>=query.encode_utf16().collect();let data:Vec<u16>=text.encode_utf16().collect();
    let(mut first,mut last,mut next,mut prev)=(None,None,None,None);let mut count=0;
    for(i,_)in data.windows(needle.len()).enumerate().filter(|(_,w)|*w==needle.as_slice()){
        count+=1;let hit=(i,count);first.get_or_insert(hit);last=Some(hit);
        if i>=sel.1{next.get_or_insert(hit);}if i+needle.len()<=sel.0{prev=Some(hit);}
    }
    let(start,number)=if previous{prev.or(last)}else{next.or(first)}?;
    Some(Hit{start,end:start+needle.len(),number,total:count})
}
pub fn replace_all(text:&str,query:&str,replacement:&str,limit:usize)->Option<(String,usize)>{
    if query.is_empty(){return Some((text.into(),0));}let count=text.matches(query).count();
    let size=text.len().checked_sub(count.checked_mul(query.len())?)?.checked_add(count.checked_mul(replacement.len())?)?;
    if size>limit{return None;}Some((text.replace(query,replacement),count))
}
#[cfg(test)]mod tests{
use super::*;
#[test]fn lines(){assert_eq!(line_offset("😀\r\nabc\r\n",2),Some(4));assert_eq!(line_offset("😀\r\nabc\r\n",3),Some(9));assert_eq!(line_offset("abc",2),None);assert_eq!(line_count("a\r\nb\r\n"),3);}
#[test]fn wrap(){let t="😀 x x";assert_eq!(find(t,"x",(0,0),false).unwrap().start,3);assert_eq!(find(t,"x",(3,4),true).unwrap().start,5);assert_eq!(find(t,"x",(5,6),false).unwrap().start,3);}
#[test]fn bounded(){assert_eq!(replace_all("aaa","a","bb",6),Some(("bbbbbb".into(),3)));assert!(replace_all("aaa","a","bb",5).is_none());}
}
