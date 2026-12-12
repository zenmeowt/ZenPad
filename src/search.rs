//! Literal, whole-word and optional case-insensitive search with UTF-16 coordinates.
pub fn line_offset(text:&str,line:usize)->Option<usize>{
    if line==0{return None;}if line==1{return Some(0);}
    let(mut row,mut offset)=(1,0);
    for c in text.chars(){offset+=c.len_utf16();if c=='\n'{row+=1;if row==line{return Some(offset);}}}None
}
pub fn line_count(text:&str)->usize{text.bytes().filter(|&b|b==b'\n').count()+1}
#[derive(Clone,Copy,Debug)]
pub struct Options{pub match_case:bool,pub whole_word:bool}
impl Default for Options{fn default()->Self{Self{match_case:true,whole_word:false}}}
pub struct Hit{pub start:usize,pub end:usize,pub number:usize,pub total:usize}
fn word(c:char)->bool{c.is_alphanumeric()||c=='_'}
fn match_end(tail:&str,query:&str,options:Options)->Option<usize>{
    if options.match_case{return tail.starts_with(query).then_some(query.len());}
    if let Some(prefix)=tail.get(..query.len()){
        if prefix.eq_ignore_ascii_case(query){return Some(query.len());}
    }
    let mut chars=tail.chars();let mut bytes=0;
    for q in query.chars(){
        let c=chars.next()?;
        if c!=q&&!c.to_lowercase().eq(q.to_lowercase()){return None;}
        bytes+=c.len_utf8();
    }
    Some(bytes)
}
fn at(text:&str,start:usize,query:&str,options:Options)->Option<usize>{
    if query.is_empty(){return None;}
    let tail=text.get(start..)?;
    if options.whole_word&&text[..start].chars().next_back().is_some_and(word){return None;}
    let end=start+match_end(tail,query,options)?;
    if options.whole_word&&text[end..].chars().next().is_some_and(word){return None;}
    Some(end)
}
fn ranges(text:&str,query:&str,options:Options,mut visit:impl FnMut(usize,usize,usize,usize)){
    if query.is_empty(){return;}
    let mut offset=0;let mut after=0;
    for (start,c) in text.char_indices(){
        if start>=after{
            if let Some(end)=at(text,start,query,options){
                visit(start,end,offset,offset+text[start..end].encode_utf16().count());after=end;
            }
        }
        offset+=c.len_utf16();
    }
}
pub fn find_with(text:&str,query:&str,sel:(usize,usize),previous:bool,options:Options)->Option<Hit>{
    let(mut first,mut last,mut next,mut prev)=(None,None,None,None);let mut count=0;
    ranges(text,query,options,|_,_,start,end|{
        count+=1;let hit=(start,end,count);first.get_or_insert(hit);last=Some(hit);
        if start>=sel.1{next.get_or_insert(hit);}if end<=sel.0{prev=Some(hit);}
    });
    let(start,end,number)=if previous{prev.or(last)}else{next.or(first)}?;
    Some(Hit{start,end,number,total:count})
}
pub fn selected_match(text:&str,query:&str,sel:(usize,usize),options:Options)->bool{
    if sel.0==sel.1||query.is_empty(){return false;}
    let mut found=false;ranges(text,query,options,|_,_,a,b|{if (a,b)==sel{found=true;}});found
}
pub fn replace_all_with(text:&str,query:&str,replacement:&str,limit:usize,options:Options)->Option<(String,usize)>{
    let mut result=String::with_capacity(text.len().min(limit));let mut last=0;let mut count=0;let mut failed=false;
    ranges(text,query,options,|start,end,_,_|{
        if failed{return;}
        let size=result.len().checked_add(start-last).and_then(|n|n.checked_add(replacement.len()));
        if size.is_none_or(|n|n>limit){failed=true;return;}
        result.push_str(&text[last..start]);result.push_str(replacement);last=end;count+=1;
    });
    if failed||result.len().checked_add(text.len()-last).is_none_or(|n|n>limit){return None;}
    result.push_str(&text[last..]);Some((result,count))
}
#[cfg(test)]mod tests{
use super::*;
#[test]fn lines(){assert_eq!(line_offset("😀\r\nabc\r\n",2),Some(4));assert_eq!(line_offset("😀\r\nabc\r\n",3),Some(9));assert_eq!(line_offset("abc",2),None);assert_eq!(line_count("a\r\nb\r\n"),3);}
#[test]fn wrap(){let t="😀 x x";let o=Options::default();assert_eq!(find_with(t,"x",(0,0),false,o).unwrap().start,3);assert_eq!(find_with(t,"x",(3,4),true,o).unwrap().start,5);assert_eq!(find_with(t,"x",(5,6),false,o).unwrap().start,3);}
#[test]fn bounded(){let o=Options::default();assert_eq!(replace_all_with("aaa","a","bb",6,o),Some(("bbbbbb".into(),3)));assert!(replace_all_with("aaa","a","bb",5,o).is_none());}
#[test]fn options(){let o=Options{match_case:false,whole_word:true};let t="😀 CAT catfish cAt cat_2 ÉLAN";
let h=find_with(t,"cat",(0,0),false,o).unwrap();assert_eq!((h.start,h.end,h.total),(3,6,2));
assert_eq!(replace_all_with(t,"cat","dog",100,o).unwrap().0,"😀 dog catfish dog cat_2 ÉLAN");
assert!(find_with(t,"élan",(0,0),false,o).is_some());
assert!(!selected_match(t,"cat",(7,10),o));
assert_eq!(replace_all_with("aaa","aa","z",10,Options::default()).unwrap().0,"za");}
}
