//! RichEdit internally represents each paragraph break with one UTF-16 CR.
//! ZenPad's document, search and recovery APIs use CRLF UTF-16 offsets.
pub fn to_document(native:&[u16],offset:usize)->usize{
    let end=offset.min(native.len());
    end+native[..end].iter().filter(|&&c|c==13).count()
}
pub fn to_native(native:&[u16],offset:usize)->usize{
    let mut document=0usize;
    for (index,&c) in native.iter().enumerate(){
        if document>=offset{return index;}
        document+=if c==13{2}else{1};
        if document>offset{return index;}
    }
    native.len()
}
#[cfg(test)]mod tests{
    use super::*;
    #[test]fn crlf_and_surrogates(){
        let native:Vec<u16>="😀\rabc\r".encode_utf16().collect();
        for i in 0..=native.len(){assert_eq!(to_native(&native,to_document(&native,i)),i);}
        assert_eq!(to_document(&native,3),4);
        assert_eq!(to_native(&native,4),3);
        assert_eq!(to_native(&native,3),2);
        assert_eq!(to_native(&native,usize::MAX),native.len());
    }
}

// A logical-line index in RichEdit's native coordinates. Build once after
// edits, then answer cursor-only status updates in O(log lines).
#[derive(Debug,Default)]
pub struct LineIndex{starts:Vec<usize>,length:usize}
impl LineIndex{
    pub fn new(text:&str)->Self{
        let mut starts=vec![0];let mut length=0;let mut cr=false;
        for c in text.chars(){
            if c=='\n'&&cr{cr=false;continue;}
            length+=c.len_utf16();cr=c=='\r';
            if matches!(c,'\r'|'\n'){starts.push(length);}
        }
        Self{starts,length}
    }
    pub fn position(&self,offset:usize)->(usize,usize){
        let offset=offset.min(self.length);let row=self.starts.partition_point(|&start|start<=offset).saturating_sub(1);
        (row+1,offset-self.starts.get(row).copied().unwrap_or(0)+1)
    }
}
#[cfg(test)]
#[test]
fn indexed_native_lines(){
    let i=LineIndex::new("😀\r\nabc\r\n");
    assert_eq!(i.position(0),(1,1));assert_eq!(i.position(2),(1,3));assert_eq!(i.position(3),(2,1));assert_eq!(i.position(6),(2,4));assert_eq!(i.position(7),(3,1));
    assert_eq!(LineIndex::new("a\nb\rc").position(4),(3,1));
}
