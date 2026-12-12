//! Local writing utilities, with UTF-16 offsets for the Windows EDIT control.
pub fn word_before_space(source:&str,caret:usize)->Option<(usize,String)>{
    let units:Vec<u16>=source.encode_utf16().collect();
    if caret==0||caret>units.len()||caret<units.len()&&!matches!(units[caret],9|10|13|32){return None;}
    let mut start=caret;
    while start>0&&matches!(units[start-1],65..=90|97..=122){start-=1;}
    if caret-start<2||caret-start>48||start>0&&!matches!(units[start-1],9|10|13|32){return None;}
    let word=String::from_utf16(&units[start..caret]).ok()?;
    if !word.bytes().all(|c|c.is_ascii_lowercase()){return None;}
    Some((start,word))
}
pub fn check_scope(text:&str,selection:(usize,usize))->Option<(usize,String)>{
    let units:Vec<u16>=text.encode_utf16().collect();
    let start=selection.0.min(units.len());
    let end=if selection.0!=selection.1{
        let end=selection.1.min(units.len());if end<start||end-start>8192{return None;}end
    }else{
        let mut end=start.saturating_add(8192).min(units.len());
        if end<units.len(){while end>start&&!matches!(units[end-1],9|10|13|32){end-=1;}}
        end
    };
    let mut start=start;
    if selection.0==selection.1&&start<units.len()&&!matches!(units[start],9|10|13|32){
        while start>0&&!matches!(units[start-1],9|10|13|32)&&end-start<8192{start-=1;}
    }
    let value=String::from_utf16(units.get(start..end)?).ok()?;
    if value.is_empty(){None}else{Some((start,value))}
}
pub fn transform(text:&str,kind:u8)->String{
    match kind{
        0=>text.to_uppercase(),
        1=>text.to_lowercase(),
        // Preserve original newline sequences and leading indentation.
        2=>{let mut out=String::with_capacity(text.len());let mut pending=String::new();
            for c in text.chars(){match c{' '|'\t'=>pending.push(c),'\r'|'\n'=>{pending.clear();out.push(c);},_=>{out.push_str(&pending);pending.clear();out.push(c);}}}out},
        3=>{let mut out=String::with_capacity(text.len());let mut capitalize=true;for c in text.chars(){if capitalize&&c.is_alphabetic(){out.extend(c.to_uppercase());capitalize=false;}else{out.push(c);}if matches!(c,'.'|'!'|'?'|'\n'){capitalize=true;}}out},
        _=>text.into()
    }
}
pub fn statistics(text:&str)->(usize,usize,usize){(text.split_whitespace().count(),text.chars().count(),text.bytes().filter(|&b|b==b'\n').count()+1)}
#[cfg(test)]mod tests{
    use super::*;
    #[test]fn boundaries(){assert_eq!(word_before_space("😀 teh",6),Some((3,"teh".into())));assert!(word_before_space("foo.teh",7).is_none());assert!(word_before_space("TEH",3).is_none());assert!(word_before_space("tehX",3).is_none());}
    #[test]fn ranges(){assert_eq!(check_scope("😀 hello wrld",(3,8)),Some((3,"hello".into())));assert!(check_scope("😀",(1,2)).is_none());assert_eq!(check_scope("teh next",(3,3)),Some((3," next".into())));assert!(check_scope("teh",(3,3)).is_none());}
    #[test]fn local_transforms(){assert_eq!(transform("  x \t\r\n  y  ",2),"  x\r\n  y");assert_eq!(transform("hello. world!",3),"Hello. World!");assert_eq!(transform("ß",0),"SS");assert_eq!(statistics("one two\r\nthree"),(3,14,2));}
}
